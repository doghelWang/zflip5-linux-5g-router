//! One picture, several cores: the glass is cut into bands, and the fast cores paint them at the same time.
//! Also here: the fast cores keep at least a middle speed while a finger is on the glass, as they would wake up too slowly for the first pictures.
use std::{io::{Seek, Write}, sync::{Condvar, Mutex, OnceLock, atomic::{AtomicUsize, Ordering}}, time::{Duration, Instant}};
type Job = (*const (dyn Fn(usize) + Sync), usize);
struct Pool { m: Mutex<(u64, Option<Jobs>)>, cv: Condvar, next: AtomicUsize, done: AtomicUsize }
#[derive(Clone, Copy)] struct Jobs(Job); unsafe impl Send for Jobs {}
const HANDS: usize = 3;
/// this thread (and not the programs that it starts) stays on the fast cores 3..7
pub fn fast_cores(on: bool) { unsafe { let mut c: libc::cpu_set_t = std::mem::zeroed(); for i in if on { 3..8 } else { 0..8 } { libc::CPU_SET(i, &mut c) } libc::sched_setaffinity(0, std::mem::size_of_val(&c), &c); } }
fn pool() -> &'static Pool { static P: OnceLock<&'static Pool> = OnceLock::new(); P.get_or_init(|| { let p: &'static Pool = Box::leak(Box::new(Pool { m: Mutex::new((0, None)), cv: Condvar::new(), next: AtomicUsize::new(0), done: AtomicUsize::new(0) }));
    for _ in 0..HANDS { std::thread::spawn(move || { fast_cores(true); let mut seen = 0; loop { let j = { let mut g = p.m.lock().unwrap(); while g.0 == seen || g.1.is_none() { g = p.cv.wait(g).unwrap() } seen = g.0; g.1.unwrap() }; work(p, j.0, seen) } }); } p }) }
fn work(p: &Pool, j: Job, turn: u64) { loop { let i = p.next.load(Ordering::Acquire); if (i >> 32) as u64 != turn & 0xffff_ffff || (i & 0xffff_ffff) >= j.1 { return } if p.next.compare_exchange_weak(i, i + 1, Ordering::AcqRel, Ordering::Relaxed).is_err() { continue } unsafe { (*j.0)(i & 0xffff_ffff) }; p.done.fetch_add(1, Ordering::AcqRel); } }
/// does f(0) .. f(n-1) on several cores and comes back when all are done. Only for the thread that draws
pub fn each(n: usize, f: impl Fn(usize) + Sync) {
    static ONE: OnceLock<bool> = OnceLock::new(); if n < 2 || *ONE.get_or_init(|| std::env::var("FLIP5_ONE").is_ok()) { for i in 0..n { f(i) } return }
    let p = pool(); static LOCK: Mutex<()> = Mutex::new(()); let Ok(_l) = LOCK.try_lock() else { for i in 0..n { f(i) } return };
    let d: &(dyn Fn(usize) + Sync) = &f; let d: *const (dyn Fn(usize) + Sync) = unsafe { std::mem::transmute(d as *const (dyn Fn(usize) + Sync)) };
    let t = { let mut g = p.m.lock().unwrap(); g.0 += 1; p.done.store(0, Ordering::Release); p.next.store((g.0 as usize & 0xffff_ffff) << 32, Ordering::Release); g.1 = Some(Jobs((d, n))); g.0 }; p.cv.notify_all(); work(p, (d, n), t);
    let mut k = 0u32; while p.done.load(Ordering::Acquire) < n { k += 1; if k > 20000 { std::thread::yield_now() } else { std::hint::spin_loop() } } p.m.lock().unwrap().1 = None;
}
/// cuts a picture (rows of `w`) into bands; f gets the number of the first row and the rows
pub fn bands(d: &mut [u32], w: usize, f: impl Fn(usize, &mut [u32]) + Sync) {
    let rows = d.len() / w; if rows < 64 { return f(0, d) } let n = ((HANDS + 1) * 2).min(rows / 16); let h = rows.div_ceil(n); let p = d.as_mut_ptr() as usize; let len = rows * w;
    each(n, |i| { let (a, b) = (i * h * w, ((i + 1) * h * w).min(len)); if a < b { f(i * h, unsafe { std::slice::from_raw_parts_mut((p as *mut u32).add(a), b - a) }) } });
}
/// speed of the fast cores while something moves. The files are opened before the rights are given away
pub struct Boost { f: Vec<(std::fs::File, String, &'static str)>, on: bool, until: Instant }
impl Boost {
    pub fn new(use_: bool) -> Boost { let mut f = vec![]; if use_ { fast_cores(true); for (p, v) in [("policy3", "1900000"), ("policy7", "1900000")] { let d = format!("/sys/devices/system/cpu/cpufreq/{p}"); let low = std::fs::read_to_string(format!("{d}/cpuinfo_min_freq")).unwrap_or_default().trim().to_string(); if let (false, Ok(h)) = (low.is_empty(), std::fs::OpenOptions::new().write(true).open(format!("{d}/scaling_min_freq"))) { f.push((h, low, v)) } } } let mut b = Boost { f, on: true, until: Instant::now() }; b.put(false); b }
    fn put(&mut self, on: bool) { if on == self.on { return } self.on = on; for (h, low, v) in &mut self.f { let _ = h.rewind(); let _ = h.write_all(if on { v.as_bytes() } else { low.as_bytes() }); } }
    pub fn touch(&mut self) { self.until = Instant::now() + Duration::from_millis(700); self.put(true) }
    pub fn rest(&mut self) { if self.on && Instant::now() > self.until { self.put(false) } }
    pub fn on(&self) -> bool { self.on }
}
impl Drop for Boost { fn drop(&mut self) { self.put(false) } }
#[cfg(test)] mod tests { #[test] fn all_once() { for n in [1usize, 2, 7, 64, 720] { for _ in 0..3000 { let mut v = vec![0u32; n * 5]; super::bands(&mut v, 5, |y, r| for (i, p) in r.iter_mut().enumerate() { *p += (y * 5 + i) as u32 + 1 }); assert!(v.iter().enumerate().all(|(i, p)| *p == i as u32 + 1)); } } } }
