//! Sound of the YouTube app. Chrome can only choose its sound device when it starts; so a small sound server of our own (PulseAudio, only for this app, only
//! while it is open) stands between: it moves the running sound to the earphones or to the speaker at once, and lets go of both as soon as the app is left.
use std::{os::unix::process::CommandExt, process::{Child, Command, Stdio}, sync::{Arc, atomic::{AtomicU8, AtomicU32, Ordering}, mpsc}, time::Duration};
const P: &str = "/opt/flip5-pulse"; const LIB: &str = "/opt/flip5-pulse/usr/lib/aarch64-linux-gnu:/opt/flip5-pulse/usr/lib/aarch64-linux-gnu/pulseaudio:/opt/flip5-pulse/usr/lib/pulse-16.1+dfsg1/modules";
/// where the sound goes: nowhere (the device is free for others), or to a device with its rate
#[derive(Clone, PartialEq, Debug)] pub enum To { Rest, Dev(String, u32) }
pub struct Snd { c: Child, tx: mpsc::Sender<(To, Option<mpsc::Sender<()>>)>, loud: Arc<AtomicU32>, pub want: To, /** 0 on the way, 1 there, 2 refused */ pub state: Arc<AtomicU8> }
fn ctl(dir: &str, a: &[&str]) -> Option<String> { let o = Command::new("timeout").args(["6", &format!("{P}/usr/bin/pactl")]).args(a).env("LD_LIBRARY_PATH", LIB).env("HOME", dir).env("XDG_RUNTIME_DIR", dir).env("PULSE_SERVER", format!("unix:{dir}/native")).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?; o.status.success().then(|| String::from_utf8_lossy(&o.stdout).trim().to_string()) }
pub fn server(dir: &str) -> String { format!("unix:{dir}/pulse/native") }
impl Snd {
    pub fn new(base: &str) -> Option<Snd> {
        let dir = format!("{base}/pulse"); let _ = std::fs::create_dir_all(&dir); let _ = std::fs::remove_file(format!("{dir}/native"));
        std::fs::write(format!("{dir}/go.pa"), format!("load-module module-native-protocol-unix auth-anonymous=1 socket={dir}/native\nload-module module-null-sink sink_name=rest\nload-module module-suspend-on-idle timeout=4\nset-default-sink rest\n")).ok()?;
        std::fs::write(format!("{dir}/daemon.conf"), "default-sample-rate = 48000\nalternate-sample-rate = 44100\nresample-method = speex-float-3\nflat-volumes = no\nenable-deferred-volume = no\nrealtime-scheduling = no\nhigh-priority = no\n").ok()?;
        let c = unsafe { Command::new(format!("{P}/usr/bin/pulseaudio")).args(["-n", "-F", &format!("{dir}/go.pa"), "-p", &format!("{P}/usr/lib/pulse-16.1+dfsg1/modules"), "--daemonize=no", "--use-pid-file=no", "--disable-shm=yes", "--exit-idle-time=-1", "--log-level=error"]).env("LD_LIBRARY_PATH", LIB).env("HOME", &dir).env("XDG_RUNTIME_DIR", &dir).env("PULSE_CONFIG", format!("{dir}/daemon.conf")).env("DBUS_SESSION_BUS_ADDRESS", "disabled:").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).pre_exec(|| { crate::par::fast_cores(false); libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM); Ok(()) }).spawn().ok()? };
        for _ in 0..60 { if std::path::Path::new(&format!("{dir}/native")).exists() { break } std::thread::sleep(Duration::from_millis(25)) }
        let (tx, rx) = mpsc::channel::<(To, Option<mpsc::Sender<()>>)>(); let state = Arc::new(AtomicU8::new(1)); let st = state.clone(); let d = dir.clone(); let hush = std::env::var("FLIP5_HUSH").is_ok(); let loud = Arc::new(AtomicU32::new(500)); let ld = loud.clone();
        std::thread::spawn(move || { let (mut cur, mut module, mut n) = (To::Rest, String::new(), 0); let mut pipe: Option<Child> = None; let mut set = 0; while let Ok((mut to, mut say)) = rx.recv() {
            while let Ok(q) = rx.try_recv() { if let Some(s) = say.take() { let _ = s.send(()); } (to, say) = q }
            if to != cur || to != To::Rest && st.load(Ordering::Relaxed) == 2 { st.store(0, Ordering::Relaxed); let mut name = "rest".to_string(); let mut new = String::new(); let mut ok = true;
                // the same device can only be opened once: first let go
                let over = |name: &str| { ctl(&d, &["set-default-sink", name]); for l in ctl(&d, &["list", "short", "sink-inputs"]).unwrap_or_default().lines() { if let Some(i) = l.split_whitespace().next() { ctl(&d, &["move-sink-input", i, name]); } } };
                if let Some(mut c) = pipe.take() { unsafe { libc::killpg(c.id() as i32, libc::SIGTERM); } let _ = c.wait(); } if !module.is_empty() { over("rest"); ctl(&d, &["unload-module", &module]); module.clear() }
                if let To::Dev(dev, rate) = &to { n += 1; name = format!("out{n}"); let bt = dev.starts_with("bluealsa"); let frag = (*rate as usize * 4 / 1000 * if bt { 60 } else { 50 }).to_string(); ok = false;
                    for _ in 0..6 { if let Some(m) = ctl(&d, &["load-module", "module-alsa-sink", &format!("device=\"{dev}\""), &format!("sink_name={name}"), "tsched=0", "mmap=0", &format!("fragments={}", if bt { 8 } else { 5 }), &format!("fragment_size={frag}"), &format!("rate={rate}"), "channels=2", "format=s16le"]) { new = m; ok = true; break } if rx.try_recv().is_ok() { break } std::thread::sleep(Duration::from_millis(700)) }
                    // earphones that the server cannot open itself: it hands the sound to aplay, which can (a little later than the picture)
                    if !ok && bt && !hush { if let Ok(mut c) = unsafe { Command::new("sh").args(["-c", "\"$1\" --raw --device=rest.monitor --rate=\"$3\" --channels=2 --format=s16le --latency-msec=60 | LD_LIBRARY_PATH= aplay -q -t raw -f S16_LE -c 2 -r \"$3\" -D \"$2\" --buffer-time=300000", "sh", &format!("{P}/usr/bin/parec"), dev, &rate.to_string()]).env("LD_LIBRARY_PATH", LIB).env("HOME", &d).env("XDG_RUNTIME_DIR", &d).env("PULSE_SERVER", format!("unix:{d}/native")).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).process_group(0).pre_exec(|| { crate::par::fast_cores(false); libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM); Ok(()) }).spawn() } { std::thread::sleep(Duration::from_millis(900)); if matches!(c.try_wait(), Ok(None)) { name = "rest".into(); new.clear(); ok = true; pipe = Some(c) } } }
                    if ok { set = ld.load(Ordering::Relaxed); ctl(&d, &["set-sink-volume", &name, &if hush { "0%".to_string() } else { format!("{:.3}", set as f32 / 1000.) }]); } }
                if ok { over(&name); module = new; cur = to } else { cur = To::Rest } st.store(if ok { 1 } else { 2 }, Ordering::Relaxed) }
            let v = ld.load(Ordering::Relaxed); if cur != To::Rest && v != set && !hush { set = v; ctl(&d, &["set-sink-volume", "@DEFAULT_SINK@", &format!("{:.3}", v as f32 / 1000.)]); } if let Some(s) = say { let _ = s.send(()); } } });
        Some(Snd { c, tx, loud, want: To::Rest, state })
    }
    pub fn to(&mut self, t: To) { if t != self.want { self.want = t.clone(); let _ = self.tx.send((t, None)); } }
    /// how loud, 0..1 as a factor
    pub fn gain(&mut self, v: f32) { let v = (v * 1000.) as u32; if self.loud.swap(v, Ordering::Relaxed) != v { let _ = self.tx.send((self.want.clone(), None)); } }
    /// lets go of the devices and waits until that is done
    pub fn rest(&mut self) { self.want = To::Rest; let (a, b) = mpsc::channel(); let _ = self.tx.send((To::Rest, Some(a))); let _ = b.recv_timeout(Duration::from_millis(900)); }
    pub fn refused(&self) -> bool { self.state.load(Ordering::Relaxed) == 2 }
    pub fn retry(&mut self) { let _ = self.tx.send((self.want.clone(), None)); }
    pub fn alive(&mut self) -> bool { matches!(self.c.try_wait(), Ok(None)) }
}
impl Drop for Snd { fn drop(&mut self) { unsafe { libc::kill(self.c.id() as i32, libc::SIGTERM); } for _ in 0..30 { if self.c.try_wait().is_ok_and(|q| q.is_some()) { return } std::thread::sleep(Duration::from_millis(20)) } let _ = self.c.kill(); let _ = self.c.wait(); } }
