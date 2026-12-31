//! Pinyin to Chinese: talks to flip5-pinyin (libime for the finger, Rime with the words of rime-ice for the Chinese). It works without a network; what it learns stays on the phone.
use serde_json::Value as J; use std::{io::Write, os::fd::AsRawFd, process::{Child, ChildStdin, ChildStdout, Command, Stdio}, time::{Duration, Instant}};
pub struct Pinyin { p: Option<(Child, ChildStdin, ChildStdout)>, owed: usize, buf: Vec<u8> }
impl Pinyin {
    pub fn new() -> Self { Pinyin { p: None, owed: 0, buf: vec![] } }
    /// it needs a moment to load its words, so it is started before the first letter
    pub fn start(&mut self) { if self.p.is_some() { return } let b = std::env::var("FLIP5_PINYIN").unwrap_or("/usr/local/lib/flip5-pinyin".into()); let d = std::env::var("FLIP5_PINYIN_DIR").unwrap_or("/var/lib/flip5/pinyin".into());
        if let Ok(mut c) = Command::new(b).arg(d).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() { let (mut i, o) = (c.stdin.take().unwrap(), c.stdout.take().unwrap()); self.buf.clear(); self.owed = 0; if i.write_all(b"x\n").is_ok() { self.owed = 1 } self.p = Some((c, i, o)); } }
    /// one order, one answer; Null = the word program does not work
    pub fn ask(&mut self, l: &str) -> J { self.start(); let Some((_, i, o)) = &mut self.p else { return J::Null }; let ok = i.write_all(format!("{}\n", l.replace('\n', " ")).as_bytes()).is_ok(); self.owed += 1; let end = Instant::now() + Duration::from_millis(2500); let mut r = J::Null; let mut bad = !ok;
        while self.owed > 0 && !bad { if let Some(k) = self.buf.iter().position(|c| *c == 10) { let q: Vec<u8> = self.buf.drain(..=k).collect(); self.owed -= 1; r = serde_json::from_slice(&q).unwrap_or(J::Null); continue } let w = end.saturating_duration_since(Instant::now()).as_millis() as i32; let mut f = libc::pollfd { fd: o.as_raw_fd(), events: libc::POLLIN, revents: 0 }; if w <= 0 || unsafe { libc::poll(&mut f, 1, w) } <= 0 { bad = true; break } let mut b = [0u8; 16384]; let n = unsafe { libc::read(o.as_raw_fd(), b.as_mut_ptr() as _, b.len()) }; if n <= 0 { bad = true } else { self.buf.extend_from_slice(&b[..n as usize]) } }
        if bad { if let Some((mut c, _, _)) = self.p.take() { let _ = c.kill(); let _ = c.wait(); } return J::Null } r }
    /// it saves what it has learned and ends
    pub fn end(&mut self) { if let Some((mut c, i, o)) = self.p.take() { drop(i); std::thread::spawn(move || { let _ = c.wait(); drop(o); }); } }
}
