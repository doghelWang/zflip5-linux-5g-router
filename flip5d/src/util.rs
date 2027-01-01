use serde_json::Value as J; use std::{io::{Read, Write}, process::{Command, Stdio}, sync::atomic::{AtomicBool, Ordering}, time::{Duration, Instant}};
pub static STOP: AtomicBool = AtomicBool::new(false);
extern "C" fn stop(_: libc::c_int) { STOP.store(true, Ordering::Relaxed) }
/// SIGTERM only says that it is time to end
pub fn gently() { unsafe { libc::signal(libc::SIGTERM, stop as *const () as usize); libc::signal(libc::SIGHUP, libc::SIG_IGN); } }
pub fn stopped() -> bool { STOP.load(Ordering::Relaxed) }
pub fn rd(p: &str) -> String { std::fs::read_to_string(p).map(|s| s.trim().to_string()).unwrap_or_default() }
pub fn num(p: &str) -> i64 { rd(p).parse().unwrap_or(0) }
pub fn load(p: &str) -> Option<J> { serde_json::from_str(&std::fs::read_to_string(p).ok()?).ok() }
pub fn put(p: &str, j: &J, sync: bool) -> std::io::Result<()> { let t = format!("{p}.new"); let mut f = std::fs::File::create(&t)?; f.write_all(j.to_string().as_bytes())?; if sync { f.sync_all()? } std::fs::rename(t, p) }
pub fn now() -> i64 { unsafe { libc::time(std::ptr::null_mut()) } }
/// local time, written as strftime does
pub fn when(t: i64, f: &str) -> String { unsafe { let mut q: libc::tm = std::mem::zeroed(); libc::localtime_r(&t, &mut q); let mut b = [0u8; 64]; let c = std::ffi::CString::new(f).unwrap(); let n = libc::strftime(b.as_mut_ptr() as _, 64, c.as_ptr(), &q); String::from_utf8_lossy(&b[..n]).into_owned() } }
/// "2027-01-01" and "08:30" as a moment
pub fn moment(d: &str, h: &str) -> Option<i64> { let g = |s: &str, a: usize, b: usize| s.get(a..b)?.parse::<i32>().ok(); unsafe { let mut q: libc::tm = std::mem::zeroed(); q.tm_year = g(d, 0, 4)? - 1900; q.tm_mon = g(d, 5, 7)? - 1; q.tm_mday = g(d, 8, 10)?; q.tm_hour = g(h, 0, 2)?; q.tm_min = g(h, 3, 5)?; q.tm_isdst = -1; Some(libc::mktime(&mut q)) } }
/// another program and what it says; it is stopped when it takes too long
pub fn sh(a: &[&str], sec: u64) -> String { let Ok(mut c) = Command::new(a[0]).args(&a[1..]).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() else { return String::new() }; let mut o = c.stdout.take().unwrap(); let t = std::thread::spawn(move || { let mut s = vec![]; let _ = o.read_to_end(&mut s); String::from_utf8_lossy(&s).into_owned() }); let end = Instant::now() + Duration::from_secs(sec);
    loop { match c.try_wait() { Ok(Some(_)) => break, Ok(None) if Instant::now() < end => std::thread::sleep(Duration::from_millis(15)), _ => { let _ = c.kill(); let _ = c.wait(); break } } } t.join().unwrap_or_default() }
/// sleeps, but not through the end
pub fn nap(sec: u64) { let end = Instant::now() + Duration::from_secs(sec); while !stopped() { let l = end.saturating_duration_since(Instant::now()); if l.is_zero() { return } let q = libc::timespec { tv_sec: l.as_secs() as _, tv_nsec: l.subsec_nanos() as _ }; unsafe { libc::nanosleep(&q, std::ptr::null_mut()); } } }
