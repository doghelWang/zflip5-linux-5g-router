//! The film: a normal Chrome window with YouTube's own player and his sign-in. Nothing steers that page: play, pause and jumping go through Linux's usual
//! control for media players (MPRIS, as the keys on a keyboard do), subtitles and speed through YouTube's own keys, and during advertisements the finger is the mouse.
use super::*; use std::sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}, mpsc};
pub enum Do { Play, Pause, Set(f32) }
#[derive(Default, Clone, Debug)] pub struct Now { pub play: bool, pub t: f32, pub d: f32, pub title: String, pub ch: String, pub rate: f32 }
pub struct Film { c: Chrome, bus: Child, pub(super) keys: Option<Keys>, tx: Option<mpsc::Sender<Do>>, pub rx: mpsc::Receiver<Now>, hold: Arc<AtomicBool>, pub gone: bool, seen: Vec<u32>, full: Instant }
pub struct Box_<T>(pub T); unsafe impl<T> Send for Box_<T> {}
fn ask(a: &str, q: &[&str]) -> Option<J> { let o = Command::new("busctl").args([&format!("--address={a}"), "--json=short", "--timeout=2"]).args(q).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?; if o.stdout.is_empty() { None } else { serde_json::from_slice(&o.stdout).ok() } }
const AT: &str = "/org/mpris/MediaPlayer2"; const PL: &str = "org.mpris.MediaPlayer2.Player";
fn follow(a: String, rx: mpsc::Receiver<Do>, tx: mpsc::Sender<Now>, hold: Arc<AtomicBool>) {
    let mut name = String::new(); let mut track = String::new(); loop {
        let c = match rx.recv_timeout(Duration::from_millis(500)) { Ok(c) => Some(c), Err(mpsc::RecvTimeoutError::Timeout) => None, Err(_) => return };
        if hold.load(Ordering::Relaxed) { continue }
        if name.is_empty() { name = ask(&a, &["list"]).and_then(|l| l.as_array()?.iter().find_map(|o| o["name"].as_str().filter(|n| n.starts_with("org.mpris.MediaPlayer2.")).map(String::from))).unwrap_or_default(); if name.is_empty() { continue } }
        if let Some(c) = c { match c { Do::Play => { ask(&a, &["call", &name, AT, PL, "Play"]); } Do::Pause => { ask(&a, &["call", &name, AT, PL, "Pause"]); } Do::Set(t) => { ask(&a, &["call", &name, AT, PL, "SetPosition", "ox", &track, &format!("{:.0}", t.max(0.) as f64 * 1e6)]); } } std::thread::sleep(Duration::from_millis(90)) }
        let Some(r) = ask(&a, &["call", &name, AT, "org.freedesktop.DBus.Properties", "GetAll", "s", PL]) else { name.clear(); continue }; let p = &r["data"][0]; let m = &p["Metadata"]["data"]; let s = |k: &str| m[k]["data"].as_str().unwrap_or("").to_string(); track = s("mpris:trackid");
        let d = m["mpris:length"]["data"].as_f64().unwrap_or(0.) / 1e6; let n = Now { play: p["PlaybackStatus"]["data"] == "Playing", t: (p["Position"]["data"].as_f64().unwrap_or(0.) / 1e6) as f32, d: if d > 360000. { 0. } else { d as f32 }, title: s("xesam:title"), ch: m["xesam:artist"]["data"][0].as_str().unwrap_or("").into(), rate: p["Rate"]["data"].as_f64().unwrap_or(1.) as f32 }; if tx.send(n).is_err() { return }
    }
}
type Old = (Option<Film>, Option<Chrome>); type New = (String, String, String, String, mpsc::Sender<Box_<Option<Film>>>);
/// one worker opens and ends the films, one after the other: his Chrome folder can only be open once. It lives as long as the app, as the programs end with it
fn work(old: Old, new: Option<New>) {
    static JOB: std::sync::OnceLock<Mutex<mpsc::Sender<Box_<(Old, Option<New>)>>>> = std::sync::OnceLock::new();
    let t = JOB.get_or_init(|| { let (tx, rx) = mpsc::channel::<Box_<(Old, Option<New>)>>(); std::thread::spawn(move || while let Ok(j) = rx.recv() { let (old, new) = j.0; drop(old); if let Some((d, p, a, u, tx)) = new { let _ = tx.send(Box_(Film::start(&d, &p, &a, &u))); } }); Mutex::new(tx) });
    if let Ok(t) = t.lock() { let _ = t.send(Box_((old, new))); }
}
/// ends what was open, then opens the film; it comes when it is ready
pub(super) fn load(dir: String, proxy: String, ao: String, url: String, old: Old) -> mpsc::Receiver<Box_<Option<Film>>> { let (tx, rx) = mpsc::channel(); work(old, Some((dir, proxy, ao, url, tx))); rx }
/// ends a film without making anybody wait
pub fn gone(o: Option<Film>) { work((o, None), None) }
impl Film {
    fn start(dir: &str, proxy: &str, ao: &str, url: &str) -> Option<Film> {
        let run = format!("{dir}/film"); let _ = std::fs::create_dir_all(&run); let _ = std::fs::remove_file(format!("{run}/bus")); let a = format!("unix:path={run}/bus");
        let bus = unsafe { Command::new("dbus-daemon").args(["--session", &format!("--address={a}"), "--nofork", "--nopidfile", "--nosyslog"]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).pre_exec(|| { crate::par::fast_cores(false); libc::setpriority(libc::PRIO_PROCESS, 0, 0); libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM); Ok(()) }).spawn().ok()? };
        for _ in 0..40 { if std::path::Path::new(&format!("{run}/bus")).exists() { break } std::thread::sleep(Duration::from_millis(25)) }
        let d = disp2(); let c = Chrome::start(dir, proxy, ao, Kind::Film(url, &a), &d)?; let (tx, r) = mpsc::channel(); let (t, rx) = mpsc::channel(); let hold = Arc::new(AtomicBool::new(false)); let h = hold.clone(); std::thread::spawn(move || follow(a, r, t, h));
        let keys = Keys::new(&d); if let Some(k) = &keys { k.park() } Some(Film { c, bus, keys, tx: Some(tx), rx, hold, gone: false, seen: vec![], full: Instant::now() })
    }
    pub fn say(&self, d: Do) { if let Some(t) = &self.tx { let _ = t.send(d); } }
    pub fn look(&mut self, o: &mut [u32]) -> bool { if !self.c.peek(&mut self.seen) && self.full.elapsed().as_millis() < 300 { return false } self.full = Instant::now(); self.c.look(o, 666) }
    pub fn freeze(&self, on: bool) { self.hold.store(on, Ordering::Relaxed); self.c.freeze(on) }
    /// dark screen: an empty tab lies in front of the film. Chrome then only plays the sound and spares the picture, as with every tab in the background
    pub fn away(&mut self, on: bool) { if on != self.gone { self.gone = on; if let Some(k) = &self.keys { k.chord(&[0xffe3, if on { 't' } else { 'w' } as u64]) } } }
    pub fn alive(&mut self) -> bool { matches!(self.c.c.try_wait(), Ok(None)) }
}
impl Drop for Film { fn drop(&mut self) { self.tx = None; self.keys = None; self.c.freeze(false); unsafe { libc::killpg(self.c.c.id() as i32, libc::SIGTERM); } for _ in 0..100 { if !self.alive() { break } std::thread::sleep(Duration::from_millis(30)) } let _ = self.bus.kill(); let _ = self.bus.wait(); } }
fn disp2() -> String { format!(":{}", disp()[1..].parse::<u32>().unwrap_or(19) + 50) }
