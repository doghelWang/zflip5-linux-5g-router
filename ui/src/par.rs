//! One picture, several cores: the glass is cut into bands, and the fast cores paint them at the same time.
//! Also here: the fast cores keep at least a middle speed while a finger is on the glass, as they would wake up too slowly for the first pictures.
use std::{io::{Seek, Write}, sync::{Condvar, Mutex, OnceLock, atomic::{AtomicUsize, Ordering}}, time::{Duration, Instant}};
type Job = (*const (dyn Fn(usize) + Sync), usize);
struct Pool { m: Mutex<(u64, Option<Jobs>)>, cv: Condvar, next: AtomicUsize, done: AtomicUsize, broke: std::sync::atomic::AtomicBool }
#[derive(Clone, Copy)] struct Jobs(Job); unsafe impl Send for Jobs {}
/// helpers; with the thread that draws they are five, one for each fast core. Measured on the phone: the small cores make one picture
/// only 0.3 ms shorter but cost more power, so they get the work behind the glass (see `many`)
const HANDS: usize = 4;
/// this thread (and not the programs that it starts) stays on the fast cores 3..7
pub fn fast_cores(on: bool) { cores(if on { 3..8 } else { 0..8 }) }
fn cores(r: std::ops::Range<usize>) { unsafe { let mut c: libc::cpu_set_t = std::mem::zeroed(); for i in r { libc::CPU_SET(i, &mut c) } libc::sched_setaffinity(0, std::mem::size_of_val(&c), &c); } }
fn pool() -> &'static Pool { static P: OnceLock<&'static Pool> = OnceLock::new(); P.get_or_init(|| { let p: &'static Pool = Box::leak(Box::new(Pool { m: Mutex::new((0, None)), cv: Condvar::new(), next: AtomicUsize::new(0), done: AtomicUsize::new(0), broke: Default::default() }));
    for _ in 0..HANDS { std::thread::spawn(move || { fast_cores(true); let mut seen = 0; loop { let j = { let mut g = p.m.lock().unwrap(); while g.0 == seen || g.1.is_none() { g = p.cv.wait(g).unwrap() } seen = g.0; g.1.unwrap() }; work(p, j.0, seen) } }); } p }) }
fn work(p: &Pool, j: Job, turn: u64) { loop { let i = p.next.load(Ordering::Acquire); if (i >> 32) as u64 != turn & 0xffff_ffff || (i & 0xffff_ffff) >= j.1 { return } if p.next.compare_exchange_weak(i, i + 1, Ordering::AcqRel, Ordering::Relaxed).is_err() { continue } let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe { (*j.0)(i & 0xffff_ffff) })); if r.is_err() { p.broke.store(true, Ordering::Release) } p.done.fetch_add(1, Ordering::AcqRel); } }
/// does f(0) .. f(n-1) on several cores and comes back when all are done. Only for the thread that draws
pub fn each(n: usize, f: impl Fn(usize) + Sync) {
    static ONE: OnceLock<bool> = OnceLock::new(); if n < 2 || *ONE.get_or_init(|| std::env::var("FLIP5_ONE").is_ok()) { for i in 0..n { f(i) } return }
    let p = pool(); static LOCK: Mutex<()> = Mutex::new(()); let Ok(_l) = LOCK.try_lock() else { for i in 0..n { f(i) } return };
    let d: &(dyn Fn(usize) + Sync) = &f; let d: *const (dyn Fn(usize) + Sync) = unsafe { std::mem::transmute(d as *const (dyn Fn(usize) + Sync)) };
    let t = { let mut g = p.m.lock().unwrap(); g.0 += 1; p.done.store(0, Ordering::Release); p.next.store((g.0 as usize & 0xffff_ffff) << 32, Ordering::Release); g.1 = Some(Jobs((d, n))); g.0 }; p.cv.notify_all(); work(p, (d, n), t);
    let mut k = 0u32; while p.done.load(Ordering::Acquire) < n { k += 1; if k > 20000 { std::thread::yield_now() } else { std::hint::spin_loop() } } p.m.lock().unwrap().1 = None;
    // an error in one piece: nobody waits for ever, and it is told only when no thread touches the picture any more
    if p.broke.swap(false, Ordering::AcqRel) { drop(_l); panic!("a piece of the picture failed") }
}
/// work behind the glass for many things at once (pictures to open, cards to paint): four threads, on whichever of the eight cores is cheapest
pub fn many<T: Sync>(v: &[T], f: impl Fn(&T) + Sync) {
    let next = AtomicUsize::new(0); let go = || { while let Some(q) = v.get(next.fetch_add(1, Ordering::Relaxed)) { f(q) } };
    std::thread::scope(|s| { for _ in 1..v.len().min(4) { s.spawn(|| { fast_cores(false); go() }); } go() });
}
/// cuts a picture (rows of `w`) into bands; f gets the number of the first row and the rows
pub fn bands(d: &mut [u32], w: usize, f: impl Fn(usize, &mut [u32]) + Sync) {
    let rows = d.len() / w; if rows < 64 { return f(0, d) } let n = ((HANDS + 1) * 2).min(rows / 16); let h = rows.div_ceil(n); let p = d.as_mut_ptr() as usize; let len = rows * w;
    each(n, |i| { let (a, b) = (i * h * w, ((i + 1) * h * w).min(len)); if a < b { f(i * h, unsafe { std::slice::from_raw_parts_mut((p as *mut u32).add(a), b - a) }) } });
}
/// speed of the fast cores while something moves. The files are opened before the rights are given away
/// lowest speeds (kHz) of the fast cores: for the first moment of a touch (the page wakes up, perhaps a new one is drawn), and while something moves.
/// The cores still go faster by themselves when the work needs it. 1.9 GHz all the time cost 290 mW instead of 110 and nobody could see it
const SPEED: [(&str, &str, &str); 2] = [("policy3", "1785600", "1171200"), ("policy7", "1843200", "1132800")];
/// speed of the fast cores while something moves. The files are opened before the rights are given away
pub struct Boost { f: Vec<(std::fs::File, [String; 3])>, at: usize, first: Instant, until: Instant }
impl Boost {
    pub fn new(use_: bool) -> Boost { let mut f = vec![]; if use_ { fast_cores(true); for (p, hi, mid) in SPEED { let d = format!("/sys/devices/system/cpu/cpufreq/{p}"); let low = std::fs::read_to_string(format!("{d}/cpuinfo_min_freq")).unwrap_or_default().trim().to_string(); if let (false, Ok(h)) = (low.is_empty(), std::fs::OpenOptions::new().write(true).open(format!("{d}/scaling_min_freq"))) { f.push((h, [low, mid.into(), hi.into()])) } } } let now = Instant::now(); let mut b = Boost { f, at: 9, first: now, until: now }; b.put(0); b }
    fn put(&mut self, at: usize) { if at == self.at { return } self.at = at; for (h, v) in &mut self.f { let _ = h.rewind(); let _ = h.write_all(v[at].as_bytes()); } }
    pub fn touch(&mut self) { let now = Instant::now(); if self.at == 0 { self.first = now + Duration::from_millis(120) } self.until = now + Duration::from_millis(400); self.put(if now < self.first { 2 } else { 1 }) }
    /// a new page has to be drawn: a short moment of full speed
    pub fn push(&mut self) { let now = Instant::now(); self.first = now + Duration::from_millis(120); self.until = now + Duration::from_millis(400); self.put(2) }
    pub fn rest(&mut self) { if self.at == 0 { return } let now = Instant::now(); if now > self.until { self.put(0) } else if now > self.first { self.put(1) } }
    pub fn on(&self) -> bool { self.at > 0 }
}
impl Drop for Boost { fn drop(&mut self) { self.put(0) } }
/// a picture as in the change from one app to another, 60 times a second, for some seconds: how long does it take?
pub fn bench(secs: u64) { use crate::{blit, gfx::*}; let mut b = Boost::new(true); let n = blit::N; let a: Vec<u32> = (0..n).map(|i| (i as u32).wrapping_mul(2654435761) | 0xff000000).collect(); let t: Vec<u32> = (0..n).map(|i| if i / 90 % 3 == 0 { 0x80404040 } else { 0 }).collect(); let mut o = vec![0u32; n]; let mut f = vec![0u32; 736 * 748]; let t0 = Instant::now(); let mut next = t0; let mut v: Vec<f32> = vec![]; let _ = W;
    while t0.elapsed().as_secs() < secs { b.touch(); let q = Instant::now(); let k = 0.5 + 0.45 * ((v.len() as f32 * 0.05).sin() * 0.5 + 0.5); o.copy_from_slice(&a); blit::dim(&mut o, 0.4); blit::zoom(&mut o, &a, k, 374., 360., 1.); blit::lay(&mut o, &t, 0, 0, 0.9, 0, 720); blit::turn(&mut f, &o, true); v.push(q.elapsed().as_secs_f32() * 1e3); next += Duration::from_micros(16667); let now = Instant::now(); if next > now { std::thread::sleep(next - now) } else { next = now } }
    let m = v.iter().sum::<f32>() / v.len() as f32; v.sort_by(f32::total_cmp); println!("{m:.2} {:.2} {:.2} {}", v[v.len() * 95 / 100], v[v.len() - 1], v.len()); }
#[cfg(test)] mod tests { #[test] fn broken_piece() { let r = std::panic::catch_unwind(|| super::each(20, |i| assert!(i != 7))); assert!(r.is_err()); let n = std::sync::atomic::AtomicUsize::new(0); super::each(20, |_| { n.fetch_add(1, std::sync::atomic::Ordering::Relaxed); }); assert_eq!(n.into_inner(), 20) }
    #[test] fn all_once() { for n in [1usize, 2, 7, 64, 720] { for _ in 0..3000 { let mut v = vec![0u32; n * 5]; super::bands(&mut v, 5, |y, r| for (i, p) in r.iter_mut().enumerate() { *p += (y * 5 + i) as u32 + 1 }); assert!(v.iter().enumerate().all(|(i, p)| *p == i as u32 + 1)); } } } }
