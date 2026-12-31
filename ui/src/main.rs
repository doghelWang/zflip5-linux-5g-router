//! The home of the phone: apps, quick switches, settings, battery. It draws and feels the finger; flip5-cover does what is asked for.
mod apps; mod blit; mod cam; mod gfx; mod icons; mod pages; mod pinyin; mod tv;
use gfx::*; use pages::*; use serde_json::{Value as J, json}; use std::io::{Read, Write}; use std::os::fd::RawFd; use std::time::Instant; use tiny_skia::Pixmap;
struct Spring { x: f32, goal: f32, v: f32 }
impl Spring {
    fn new(x: f32) -> Self { Spring { x, goal: x, v: 0. } } fn still(&self) -> bool { self.x == self.goal && self.v == 0. } fn set(&mut self, x: f32) { *self = Spring::new(x) }
    fn step(&mut self, dt: f32, k: f32) { if self.still() { return } let c = 2. * k.sqrt() * 0.92; for _ in 0..4 { let h = dt / 4.; self.v += (k * (self.goal - self.x) - c * self.v) * h; self.x += self.v * h; } if (self.x - self.goal).abs() < 0.0015 && self.v.abs() < 0.03 { self.x = self.goal; self.v = 0.; } }
}
fn raw(n: &str) -> Option<RawFd> { let c = std::ffi::CString::new(n).unwrap(); let f = unsafe { libc::open(c.as_ptr(), libc::O_RDWR | libc::O_NONBLOCK | libc::O_CLOEXEC) }; (f >= 0).then_some(f) }
fn vibrator() -> Option<RawFd> { for i in 0..40 { if std::fs::read_to_string(format!("/sys/class/input/event{i}/device/name")).is_ok_and(|s| s.trim() == "Flip 5 vibration") { return raw(&format!("/dev/input/event{i}")) } } None }
pub fn drain(f: RawFd) { let mut b = [0u8; 24 * 64]; for _ in 0..50 { if unsafe { libc::read(f, b.as_mut_ptr() as _, b.len()) } <= 0 { break } } }
fn say(j: J) { let mut o = std::io::stdout().lock(); let _ = writeln!(o, "{j}"); let _ = o.flush(); }
#[derive(Clone, Copy, PartialEq, Debug)]
enum Way { None, Off, Sub, Pages, Shade, Scroll, Back, Slide(usize), Up }
struct Finger { down: bool, x0: f32, y0: f32, x: f32, y: f32, t: Instant, way: Way, from: f32, hist: Vec<(f32, f32, Instant)>, held: bool }
struct Pic { p: Pixmap, hits: Vec<Hit> }
struct Ui {
    g: Gfx, wall: Pixmap, soft: Pixmap, bright: Pixmap, py: pinyin::Pinyin, kdown: Instant, krep: Instant, gaps: (Instant, f32, u32), d: J, flip: bool, hidden: bool, dirty: bool, stale: bool,
    old: [bool; 5], base: Option<Pic>, grids: Vec<Pic>, dock: Option<Pic>, shade_: Option<Pic>, body_: Vec<(Page, Pic, Pic, bool)>, bgs: Vec<(&'static str, Pixmap)>, loc: apps::Loc, wid: i64, gone: i64, seq: i64, from_: Option<(f32, f32)>, pend: Option<Instant>, late: Option<J>, app: String, kept: std::collections::HashMap<String, J>, rx: Option<std::sync::mpsc::Receiver<(&'static str, Pixmap)>>, dots: Option<(f32, Pixmap)>, note: Option<(Pixmap, Instant)>,
    at: Spring, sh: Spring, stack: Vec<Page>, top: Spring, slide: bool, org: (f32, f32), scroll: f32, sv: f32, press: String, pr: Spring, f: Finger,
    vol: f32, bri: f32, own: Instant, sent: (i32, i32), out: Vec<u32>, tmp: Vec<u32>, fbuf: Vec<u32>, fb: RawFd, vib: Option<RawFd>, eff: i16, minute: i64, stat: (u32, f32, f32, u32), turn: Spring,
}
impl Ui {
    fn buzz(&mut self, ms: u16, p: u32) { if self.d["snd"] == "silent" { return } let Some(f) = self.vib else { return };
        let mut e = [0u8; 48]; e[0] = 0x50; e[2..4].copy_from_slice(&self.eff.to_ne_bytes()); e[10..12].copy_from_slice(&ms.to_ne_bytes()); e[16..18].copy_from_slice(&((65535 * p / 100) as u16).to_ne_bytes());
        unsafe { if libc::ioctl(f, 0x40304580u32 as _, e.as_mut_ptr()) < 0 { return } self.eff = i16::from_ne_bytes([e[2], e[3]]); let mut v = [0u8; 24]; v[16] = 0x15; v[18..20].copy_from_slice(&self.eff.to_ne_bytes()); v[20] = 1; libc::write(f, v.as_ptr() as _, 24); } }
    fn n(&self) -> usize { grid(&self.d).len().max(1) }
    fn page(&self) -> Option<Page> { if self.top.goal > 0.5 { self.stack.last().copied() } else if self.stack.len() > 1 { Some(self.stack[self.stack.len() - 2]) } else { None } }
    /// makes the pictures that are needed and out of date
    fn prepare(&mut self) { self.prep(false) }
    /// ready: also what is not seen yet but may be pulled in at any moment
    fn prep(&mut self, ready: bool) {
        let m = clock().2; if m != self.minute { self.minute = m; self.stale = true; }
        let moving = self.f.down && !matches!(self.f.way, Way::None | Way::Off | Way::Slide(_)) || self.sv != 0. || !self.sh.still() || !self.at.still(); if self.stale && (!moving || self.base.is_none()) { self.stale = false; self.old = [true; 5]; self.dots = None; }
        let mut old = self.old; let n = self.stack.len(); let calm = self.top.still() && self.sh.still() && self.at.still(); let home = (n == 0 || n == 1 && self.top.x < 1.) && (calm || !self.press.is_empty() && n == 0);
        let keep = [!home, !home, !home, self.sh.x <= 0. && !ready || !self.sh.still() && self.shade_.is_some(), self.top.x < 1. && !self.top.still() && self.top.goal < 0.5]; self.old = [0, 1, 2, 3, 4].map(|i| old[i] && keep[i]); for i in 0..5 { old[i] &= !keep[i] }      // the old pictures stay until the new ones are there: a finger may ask for them
        let (d, press, p, vol, bri) = (std::mem::take(&mut self.d), self.press.clone(), self.pr.x, self.vol, self.bri); { let loc = self.loc.clone(); let l = Look { d: &d, press: &press, p, vol, bri, loc: &loc };
        if let Some(r) = &self.rx { while let Ok(b) = r.try_recv() { if !self.bgs.iter().any(|q| q.0 == b.0) { self.bgs.push(b) } } }
        if old[0] || self.base.is_none() { let hits = base(&mut self.g, &l, &self.wall, &self.bright); self.base = Some(Pic { p: self.g.p.clone(), hits }); }
        if old[1] || self.grids.is_empty() { self.grids.clear(); for a in grid(&d) { self.g.clear(); let hits = icons(&mut self.g, &l, &a); self.grids.push(Pic { p: self.g.p.clone(), hits }); } }
        if old[2] || self.dock.is_none() { self.g.clear(); let hits = dock(&mut self.g, &l); self.dock = Some(Pic { p: self.g.p.clone(), hits }); }
        if self.dots.as_ref().is_none_or(|q| q.0 != self.at.x) { self.g.clear(); dots(&mut self.g, self.grids.len(), self.at.x); self.dots = Some((self.at.x, self.g.p.clone())); }
        if (self.sh.x > 0. || ready) && (old[3] || self.shade_.is_none()) { let hits = shade(&mut self.g, &l); self.shade_ = Some(Pic { p: self.g.p.clone(), hits }); }
        if old[4] { self.body_.clear() } for q in self.stack.clone() { if !self.body_.iter().any(|b| b.0 == q) { if q == Page::Win { let k = apps::bg_key(&d["win"]); if !self.bgs.iter().any(|b| b.0 == k) { self.g.clear(); apps::bg(&mut self.g, k); self.bgs.push((k, self.g.p.clone())); } let w = apps::page(&mut self.g, &l); self.body_.push((q, Pic { p: w.body, hits: w.hits }, Pic { p: w.head, hits: w.hh }, w.full)); continue } let (p, hits) = body(&mut self.g, &l, q); self.g.clear(); let h = head(&mut self.g, &l, title(q)); self.body_.push((q, Pic { p, hits }, Pic { p: self.g.p.clone(), hits: h }, false)); } } }
        self.d = d;
    }
    fn unpress(&mut self) { let id = self.press.clone(); let dockp = DOCK.iter().any(|n| id == format!("app|{n}")); self.old[3] = true; self.old[if !self.stack.is_empty() { 4 } else if dockp { 2 } else { 1 }] = true; }
    fn put_home(&self, o: &mut [u32]) { o.copy_from_slice(blit::px(&self.base.as_ref().unwrap().p)); let (h, k) = (H as i32, self.g.k); let (a, b) = ((160. * k + self.g.oy) as i32, (492. * k + self.g.oy) as i32);
        for (i, p) in self.grids.iter().enumerate() { let x = ((i as f32 - self.at.x) * W as f32).round() as i32; blit::lay(o, blit::px(&p.p), x, 0, 1., a, b); } blit::lay(o, blit::px(&self.dots.as_ref().unwrap().1), 0, 0, 1., b, b + 30); blit::lay(o, blit::px(&self.dock.as_ref().unwrap().p), 0, 0, 1., 480, h); }
    fn put_page(&self, o: &mut [u32], p: Page, scroll: f32) { let q = self.body_.iter().find(|q| q.0 == p).unwrap(); let c = u32::from_le_bytes([DARK.0, DARK.1, DARK.2, 255]); let y = (TOP * self.g.k + self.g.oy) as i32; if p == Page::Win { let k = apps::bg_key(&self.d["win"]); if let Some(b) = self.bgs.iter().find(|b| b.0 == k) { o.copy_from_slice(blit::px(&b.1)) } else { o.fill(c) } if q.3 { blit::lay(o, blit::px(&q.1.p), 0, 0, 1., 0, H as i32); blit::lay(o, blit::px(&q.2.p), 0, 0, 1., 0, y + 1); return } } else { o.fill(c); } blit::lay(o, blit::px(&q.1.p), 0, -scroll.round() as i32, 1., y, H as i32); blit::lay(o, blit::px(&q.2.p), 0, 0, 1., 0, y + 1); }
    fn draw(&mut self) {
        self.prepare(); let mut o = std::mem::take(&mut self.out); let mut t = std::mem::take(&mut self.tmp); let n = self.stack.len(); let x = self.top.x.clamp(0., 1.);
        if n == 0 || (n == 1 && x < 1.) { self.put_home(&mut o) } else if x < 1. { self.put_page(&mut o, self.stack[n - 2], 0.) }
        if n > 0 { let p = self.stack[n - 1]; if x >= 1. { self.put_page(&mut o, p, self.scroll) } else if x > 0. { self.put_page(&mut t, p, self.scroll); blit::dim(&mut o, 0.5 * x); if self.slide { blit::lay(&mut o, &t, ((1. - x) * W as f32) as i32, 0, 1., 0, H as i32) } else { let k0 = 0.14; let (cx, cy) = ((self.org.0 - k0 * 374.) / (1. - k0), (self.org.1 - k0 * 360.) / (1. - k0)); blit::zoom(&mut o, &t, k0 + (1. - k0) * self.top.x, cx, cy, x * 4.) } } }
        let s = self.sh.x.clamp(0., 1.); if s > 0. { let q = blit::px(&self.soft); if s >= 1. { o.copy_from_slice(q) } else { blit::lay(&mut o, q, 0, 0, (s * 1.3).min(1.), 0, H as i32) } if let Some(p) = &self.shade_ { blit::lay(&mut o, blit::px(&p.p), 0, ((self.sh.x - 1.) * 150.) as i32, s, 0, H as i32); } }
        if let Some((p, _)) = &self.note { blit::lay(&mut o, blit::px(p), 0, 0, 1., 0, 160); }
        if self.turn.x < 1. { blit::dim(&mut o, 0.9 * (1. - self.turn.x)); }
        blit::turn(&mut self.fbuf, &o, self.flip); self.out = o; self.tmp = t; unsafe { libc::pwrite(self.fb, self.fbuf.as_ptr() as _, self.fbuf.len() * 4, 0); }
    }
    fn target(&self, x: f32, y: f32) -> Option<Hit> {
        let near = |v: &[Hit], dy: f32| -> Option<Hit> { let mut best: Option<(f32, &Hit)> = None; for h in v { let dx = (h.x - x).max(0.).max(x - h.x - h.w); let q = y + dy; let e = (h.y - q).max(0.).max(q - h.y - h.h); let z = dx.hypot(e); if z <= 12. && best.is_none_or(|b| z < b.0) { best = Some((z, h)) } } best.map(|b| b.1.clone()) };
        if self.sh.goal > 0.5 { return self.shade_.as_ref().and_then(|p| near(&p.hits, 0.)) }
        if let Some(p) = self.page() { let q = self.body_.iter().find(|q| q.0 == p)?; return if q.3 { near(&q.2.hits, 0.).or_else(|| near(&q.1.hits, 0.)) } else if y < TOP { near(&q.2.hits, 0.) } else { near(&q.1.hits, self.scroll / self.g.k) } }
        let i = self.at.goal as usize; near(&self.dock.as_ref()?.hits, 0.).or_else(|| near(&self.base.as_ref().unwrap().hits, 0.)).or_else(|| self.grids.get(i).and_then(|p| near(&p.hits, 0.)))
    }
    fn smax(&self) -> f32 { self.page().and_then(|p| self.body_.iter().find(|q| q.0 == p)).map_or(0., |q| if q.1.p.height() <= H { 0. } else { (q.1.p.height() as f32 - 660.).max(0.) }) }
    fn hold(&mut self, id: &str) { self.unpress(); self.press = id.into(); if id.is_empty() { return } self.pr.x = 1.; self.pr.goal = 1.; self.pr.v = 0.; self.unpress(); self.dirty = true; }
    fn release(&mut self) { if !self.press.is_empty() { self.pr.goal = 0.; self.dirty = true; } }
    fn finger_down(&mut self, x: f32, y: f32) {
        let n = Instant::now(); let coast = self.sv.abs() > 60.; self.sv = 0.; self.f = Finger { down: true, x0: x, y0: y, x, y, t: n, way: Way::None, from: 0., hist: vec![(x, y, n)], held: false }; say(json!({"op": "act"}));
        if coast || !self.top.still() && (self.top.x - self.top.goal).abs() > 0.3 { self.f.way = Way::Off; return }
        if let Some(h) = self.target(x, y) { self.hold(&h.id); if let Some(k) = h.id.strip_prefix("key|") { self.f.way = Way::Off; self.krep = Instant::now() + std::time::Duration::from_millis(480); self.key(&k.to_string(), x, y) } }
    }
    /// another thumb while the first is still down: letters count, nothing else
    fn thumb(&mut self, x: f32, y: f32) { if let Some(h) = self.target(x, y) { if let Some(k) = h.id.strip_prefix("key|") { self.hold(&h.id); self.key(&k.to_string(), x, y) } } }
    fn finger_move(&mut self, x: f32, y: f32) {
        let n = Instant::now(); self.f.x = x; self.f.y = y; self.f.hist.push((x, y, n)); if self.f.hist.len() > 12 { self.f.hist.remove(0); } let (dx, dy) = (x - self.f.x0, y - self.f.y0);
        if self.f.way == Way::None && dx.hypot(dy) > 16. {
            let side = dx.abs() > dy.abs(); let shade = self.sh.goal > 0.5; let slot = SLIDE.iter().position(|q| self.f.y0 >= q.0 - 5. && self.f.y0 <= q.0 + 71.);
            self.f.way = if shade { if let (true, Some(i)) = (side, slot) { Way::Slide(i) } else if !side { self.f.from = self.sh.x; Way::Shade } else { Way::Off } }
                else if self.page().is_some() { if side && dx > 0. && self.f.x0 < 70. && self.sub() { Way::Sub } else if side && dx > 0. && self.f.x0 < 70. { self.slide = true; self.f.from = 1.; Way::Back } else if side { Way::Off } else if dy > 0. && self.f.y0 < 58. { self.f.from = 0.; Way::Shade } else if dy < 0. && self.f.y0 > 630. { Way::Up } else { self.f.from = self.scroll; Way::Scroll } }
                else if side { self.f.from = self.at.x; Way::Pages } else if dy > 0. { self.f.from = 0.; Way::Shade } else { Way::Off };
            if !self.press.is_empty() { self.pr.set(0.); self.unpress(); self.press.clear(); } let d = if side { dx } else { dy }; let s = 16. * d.signum(); if side { self.f.x0 += s } else { self.f.y0 += s }
        }
        let (dx, dy) = (x - self.f.x0, y - self.f.y0); let k = self.g.k;
        match self.f.way {
            Way::Pages => { let m = self.n() as f32 - 1.; let mut q = self.f.from - dx * k / W as f32; if q < 0. { q *= 0.3 } if q > m { q = m + (q - m) * 0.3 } self.at.x = q; self.at.v = 0.; }
            Way::Shade => { self.sh.x = (self.f.from + dy / 330.).clamp(0., 1.); self.sh.v = 0.; } Way::Back => { self.top.x = (1. - dx * k / W as f32).clamp(0., 1.); self.top.v = 0.; }
            Way::Scroll => { let m = self.smax(); let mut q = self.f.from - dy * k; if q < 0. { q *= 0.35 } if q > m { q = m + (q - m) * 0.35 } self.scroll = q; } Way::Slide(i) => self.slider(i, x, false), _ => return }
        self.dirty = true;
    }
    fn slider(&mut self, i: usize, x: f32, end: bool) {
        let v = ((x - 57.) / 634.).clamp(0., 1.); self.own = Instant::now(); self.old[3] = true; self.dirty = true;
        if i == 0 { self.bri = v; let n = 40 + (v * v * 560.) as i32; if end || (n - self.sent.0).abs() > 14 { self.sent.0 = n; say(json!({"op": "bright", "v": n, "end": end})) } } else { let n = (v * 10.).round() as i32; if n != self.sent.1 { self.sent.1 = n; self.buzz(12, 45); say(json!({"op": "vol", "v": n})) } self.vol = if end { n as f32 / 10. } else { v }; }
    }
    fn speed(&self) -> (f32, f32) { let h = &self.f.hist; let Some(b) = h.last() else { return (0., 0.) }; if b.2.elapsed().as_millis() > 60 { return (0., 0.) } let a = h.iter().find(|q| b.2.duration_since(q.2).as_millis() < 90).unwrap_or(b); let t = b.2.duration_since(a.2).as_secs_f32(); if t < 0.008 { (0., 0.) } else { ((b.0 - a.0) / t, (b.1 - a.1) / t) } }
    fn finger_up(&mut self) {
        self.f.down = false; let (vx, vy) = self.speed(); let k = self.g.k; let w = W as f32; self.dirty = true; say(json!({"op": "act"}));
        match self.f.way {
            Way::Pages => { let m = self.n() as f32 - 1.; let b = self.f.from.round(); let g = if vx < -350. { b + 1. } else if vx > 350. { b - 1. } else { self.at.x.round() }; self.at.goal = g.clamp(0., m); self.at.v = -vx * k / w; if self.at.goal != b { self.buzz(12, 40) } }
            Way::Shade => { let g = if vy > 300. { 1. } else if vy < -300. { 0. } else { self.sh.x.round() }; if g > 0.5 && self.f.from < 0.5 { self.buzz(14, 45) } self.sh.goal = g; self.sh.v = (vy / 330.).clamp(-8., 8.); }
            Way::Back => { let back = vx > 350. || (self.top.x < 0.6 && vx > -200.); if back { self.top.goal = 0.; self.buzz(14, 45); self.left() } self.top.v = (-vx * k / w).clamp(-8., 8.); }
            Way::Sub => { if self.f.x - self.f.x0 > 90. { self.back() } }
            Way::Up => { if vy < -200. { self.home(false) } } Way::Scroll => { self.sv = (-vy * k).clamp(-4500., 4500.) } Way::Slide(i) => { let x = self.f.x; self.slider(i, x, true) }
            Way::None if !self.f.held => { let (x, y) = (self.f.x0, self.f.y0); if self.sh.goal > 0.5 { if let Some(i) = SLIDE.iter().position(|q| y >= q.0 - 5. && y <= q.0 + 71.) { self.slider(i, x, true); self.release(); return } } let id = self.press.clone(); let at = self.target(x, y); self.release(); if !id.is_empty() { self.act(&id, at) } } _ => {} }
        self.release();
    }
    fn home(&mut self, now: bool) { self.slide = false; self.left(); if now { self.loc = apps::Loc { show: true, ..Default::default() } } if self.stack.len() > 1 { let l = self.stack.pop().unwrap(); self.stack = vec![l]; } if now { self.stack.clear(); self.top.set(0.); self.sh.set(0.); self.at.set(0.); self.scroll = 0.; } else { self.top.goal = 0.; self.sh.goal = 0. } self.dirty = true; }
    /// a window has steps of its own: a thread, a password, a question
    fn sub(&self) -> bool { let w = &self.d["win"]; self.page() == Some(Page::Win) && (!self.loc.who.is_empty() || w["view"] == "write" || w["view"] == "to" || w["kb"].as_str().is_some_and(|k| !k.is_empty()) || w["ask"].as_str().is_some_and(|k| !k.is_empty()) && w["n"] == "power" || w["vs"]["s"].as_str().is_some_and(|k| !k.is_empty()) || w["bt"] == true && w["solo"] != true) }
    fn back(&mut self) {
        if !self.sub() { self.top.goal = 0.; self.left(); return } let w = self.d["win"].clone(); self.old[4] = true; self.dirty = true;
        if w["vs"]["s"].as_str().is_some_and(|k| !k.is_empty()) || w["bt"] == true { say(json!({"op": "tap", "b": "M6"})) } else if !self.loc.who.is_empty() && w["view"] == "sms" { self.loc.who.clear(); self.loc.sel.clear(); self.scroll = 0. } else if w["n"] == "wifi" { say(json!({"op": "kbclose"})) } else if w["n"] == "power" { say(json!({"op": "tap", "b": "LB"})) } else { say(json!({"op": "tap", "b": "Q1"})) }
    }
    /// the window is closed here; the program behind must know
    fn left(&mut self) { self.py.end(); if self.pend.take().is_some() { self.late = None; self.gone = self.wid + 1; self.loc = apps::Loc { show: true, ..Default::default() }; say(json!({"op": "leave"})); return } if self.stack.contains(&Page::Win) && self.gone != self.wid { self.gone = self.wid; self.loc = apps::Loc { show: true, ..Default::default() }; say(json!({"op": "leave"})) } }
    fn writing(&self) -> bool { self.d["win"]["n"] == "phone" && self.d["win"]["view"] == "write" }
    /// the letter that was hit and its neighbours that may have been meant, with -log10 of their chance
    fn near(&self, c: &str, x: f32, y: f32) -> String { let Some(q) = self.body_.iter().find(|q| q.0 == Page::Win) else { return c.into() }; let d = |h: &Hit| ((x - h.x - h.w / 2.) / 23.).powi(2) * 0.217 + ((y - h.y - h.h / 2.) / 26.).powi(2) * 0.217; let l: Vec<(f32, &Hit, &str)> = q.1.hits.iter().filter_map(|h| h.id.strip_prefix("key|").filter(|k| k.len() == 1 && k.as_bytes()[0].is_ascii_lowercase()).map(|k| (d(h), h, k))).collect(); let d0 = l.iter().find(|q| q.2 == c).map_or(0., |q| q.0); let mut o = vec![(0f32, c)];
        for (e, h, k) in &l { if *k != c && (h.x - x).max(x - h.x - h.w) < 25. && (h.y - y).max(y - h.y - h.h) < 18. && e - d0 < 3.4 { o.push(((e - d0).max(0.01), k)) } } o.sort_by(|a, b| a.0.total_cmp(&b.0)); o.iter().map(|q| format!("{}:{:.2}", q.1, q.0)).collect::<Vec<_>>().join(",") }
    fn py(&mut self, l: &str) { let a = self.py.ask(l); let g = |k: &str| -> Vec<String> { a[k].as_array().map(|v| v.iter().filter_map(|q| q.as_str().map(String::from)).collect()).unwrap_or_default() }; if let Some(o) = a["out"].as_str() { self.loc.pw.push_str(o) } self.loc.pre = a["pre"].as_str().unwrap_or("").into(); self.loc.cand = g("c"); self.loc.next = if self.loc.pre.is_empty() { g("next") } else { vec![] }; self.loc.more = 0; }
    /// words that often follow
    fn guess(&mut self) { self.loc.next.clear(); let t: Vec<char> = self.loc.pw.chars().collect(); if self.loc.cn && t.last().is_some_and(|c| ('\u{4e00}'..='\u{9fff}').contains(c)) { let q: String = t[t.len().saturating_sub(12)..].iter().collect(); let a = self.py.ask(&format!("n {q}")); self.loc.next = a["next"].as_array().map(|v| v.iter().filter_map(|q| q.as_str().map(String::from)).collect()).unwrap_or_default(); } }
    fn key(&mut self, k: &str, x: f32, y: f32) {
        self.buzz(12, 45); self.kdown = Instant::now(); let write = self.writing(); let max = if write { 480 } else { 63 }; let was = self.loc.pw.clone(); self.old[4] = true; self.dirty = true;
        if write { let cn = self.loc.cn; let typing = !self.loc.pre.is_empty(); match k {
            "lang" => { if typing { self.py("r") } self.loc.cn = !cn; self.loc.shift = 0; self.loc.next.clear(); self.loc.more = 0; self.mode() } "nine" => { self.loc.nine = !self.loc.nine; self.mode() }
            "sym" => { if typing { self.py("s 0") } self.loc.sym = !self.loc.sym; self.loc.next.clear() } "more" => self.loc.more += 1, "less" => self.loc.more = self.loc.more.saturating_sub(1), "cut" => if typing { self.py("k '") }, "raw" => { self.py("r"); self.guess() }
            "back" if typing => self.py("b"), "space" if typing => { self.py("s 0"); if self.loc.pre.is_empty() { self.guess() } }
            _ if k.starts_with("@c") => { self.py(&format!("s {}", &k[2..])); if self.loc.pre.is_empty() { self.guess() } } _ if k.starts_with("@n") => { if let Some(t) = k[2..].parse::<usize>().ok().and_then(|i| self.loc.next.get(i).cloned()) { self.loc.pw.push_str(&t); let _ = self.py.ask(&format!("l {t}")); self.guess() } }
            _ if k.starts_with("@t") => { if typing { self.py("s 0") } self.loc.pw.push_str(&k[2..]); self.loc.next.clear() } _ if k.starts_with("@9") => { let q = k[2..].chars().map(|c| format!("{c}:0")).collect::<Vec<_>>().join(","); if self.loc.pre.chars().count() < 60 { self.py(&format!("k {q}")) } }
            _ if cn && !self.loc.sym && k.len() == 1 && k.as_bytes()[0].is_ascii_lowercase() => { let q = self.near(k, x, y); if self.loc.pre.chars().count() < 60 { self.py(&format!("k {q}")) } }
            _ => self.plain(k, max, write) } if matches!(k, "back" | "space") && !typing { self.guess() } } else { self.plain(k, max, write) }
        if self.loc.pw.chars().count() > max { self.loc.pw = self.loc.pw.chars().take(max).collect() } if write && self.loc.pw != was { self.seq += 1; say(json!({"op": "text", "t": self.loc.pw, "q": self.seq})) }
    }
    fn mode(&self) { say(json!({"op": "kbmode", "cn": self.loc.cn, "nine": self.loc.nine})) }
    fn plain(&mut self, k: &str, max: usize, write: bool) { let l = &mut self.loc; let n = l.pw.chars().count(); match k { "back" => { l.pw.pop(); } "shift" => l.shift = (l.shift + 1) % 2, "sym" => l.sym = !l.sym, "show" => l.show = !l.show, "space" => if n < max { l.pw.push(' ') }, "enter" => { if write { say(json!({"op": "tap", "b": "SEND"})) } else if l.pw.len() >= 8 { let p = l.pw.clone(); say(json!({"op": "wifi", "pw": p})) } } c => { if n < max { l.pw.push_str(c) } l.shift = 0 } } }
    fn window(&mut self, old: &J) {
        let w = self.d["win"].clone(); if w.is_null() { self.py.end(); self.d["win"] = old.clone(); if self.pend.is_some() || old["n"] == "splash" { return } if self.stack.last() == Some(&Page::Win) { if self.top.goal > 0.5 { self.slide = false; self.top.goal = 0.; self.gone = self.wid; self.loc = apps::Loc { show: true, ..Default::default() }; if self.hidden { self.stack.pop(); self.top.set(if self.stack.is_empty() { 0. } else { 1. }) } } } else { self.stack.retain(|q| *q != Page::Win) } return }
        let id = w["id"].as_i64().unwrap_or(0); if id == self.gone { return } self.pend = None; if !matches!(w["n"].as_str(), Some("voice" | "power")) && !w["call"].is_object() && id != self.wid || id == self.wid && !w["sms"].is_null() { let mut c = w.clone(); for k in ["vs", "kb", "note", "join", "text", "nice", "num", "call"] { if let Some(o) = c.as_object_mut() { o.remove(k); } } if !self.app.is_empty() { self.kept.insert(self.app.clone(), c); } } if w["kb"] != old["kb"] && w["n"] == "wifi" { self.loc.pw = w["text"].as_str().unwrap_or("").into(); self.loc.shift = 0; self.loc.sym = false } if w["view"] == "write" && (w["q"].as_i64() == Some(self.seq) || old["view"] != "write") { self.loc.pw = w["text"].as_str().unwrap_or("").into() } if w["view"] == "write" || w["view"] == "to" { self.loc.sel.clear() } if w["n"] != old["n"] || w["bt"] != old["bt"] || w["view"] != old["view"] || w["kb"] != old["kb"] { self.scroll = 0. }
        if w["view"] == "write" && old["view"] != "write" { self.loc.cn = w["kbcn"] == true; self.loc.nine = w["kb9"] == true; self.loc.pre.clear(); self.loc.cand.clear(); self.loc.next.clear(); self.loc.more = 0; self.loc.sym = false; if self.loc.cn { self.py.start() } } if w["view"] != "write" { self.py.end() }
        if id != self.wid { let (cn, nine) = (w["kbcn"] == true, w["kb9"] == true); self.wid = id; self.loc = apps::Loc { show: true, pw: if w["view"] == "write" { self.loc.pw.clone() } else { String::new() }, cn, nine, ..Default::default() }; self.scroll = 0.; if self.stack.last() == Some(&Page::Win) { self.top.goal = 1.; if self.top.x < 0.5 { self.top.set(0.); self.top.goal = 1. } } else { self.raise() } }
    }
    fn raise(&mut self) { let deep = self.top.goal > 0.5 && !self.stack.is_empty(); if !deep { self.stack.clear() } self.stack.retain(|q| *q != Page::Win); self.stack.push(Page::Win); self.slide = deep; self.org = self.from_.take().unwrap_or((374., 333.)); self.sh.goal = 0.; self.scroll = 0.; self.top.set(if self.hidden { 1. } else { 0. }); self.top.goal = 1.; self.old[4] = true; self.body_.retain(|q| q.0 != Page::Win); }
    fn act(&mut self, id: &str, at: Option<Hit>) {
        self.buzz(26, 70); let (k, n) = id.split_once('|').unwrap_or((id, "")); let h = at.unwrap_or(Hit { x: 324., y: 280., w: 100., h: 100., id: String::new() });
        match (k, n) {
            ("back", _) => { self.slide = false; self.back() }
            ("tap", b) => say(json!({"op": "tap", "b": b})), ("voice", b) => say(json!({"op": "voice", "k": b})), ("pick", b) => { let (a, i) = b.split_once('|').unwrap_or((b, "0")); say(json!({"op": "pick", "k": a, "i": i.parse::<i32>().unwrap_or(0)})) }
            ("loc", w) => { self.loc.who = w.into(); self.loc.sel.clear(); self.old[4] = true; self.prepare(); self.scroll = self.smax(); say(json!({"op": "seen", "who": w})) } ("sel", i) => { self.loc.sel = if self.loc.sel == i { String::new() } else { i.into() }; self.old[4] = true } ("reply", w) => { say(json!({"op": "reply", "who": w})); self.loc.who.clear() } ("del", i) => { self.loc.sel.clear(); say(json!({"op": "del", "id": i})) }
            ("app", "Settings" | "Battery" | "Hotspot") => { let p = match n { "Settings" => Page::Settings, "Battery" => Page::Battery, _ => Page::Hotspot }; let deep = self.top.goal > 0.5 && !self.stack.is_empty();
                if self.sh.goal > 0.5 && self.stack.last() == Some(&p) { self.sh.goal = 0.; return } if self.stack.contains(&Page::Win) { self.left(); self.stack.retain(|q| *q != Page::Win) } if !deep { self.stack.clear() } self.stack.retain(|q| *q != p); self.stack.push(p); self.scroll = 0.; self.org = ((h.x + h.w / 2.) * self.g.k + self.g.ox, (h.y + h.h / 2.) * self.g.k + self.g.oy); self.slide = deep; self.top.set(0.); self.top.goal = 1.; self.sh.goal = 0.; }
            ("app" | "open", _) => { self.from_ = Some(((h.x + h.w / 2.) * self.g.k + self.g.ox, (h.y + h.h / 2.) * self.g.k + self.g.oy - if self.page().is_some() && self.sh.goal < 0.5 { self.scroll } else { 0. })); self.sh.goal = 0.;
                let stub = match n { "Call" => json!({"n": "phone", "view": "call"}), "SMS" => json!({"n": "phone", "view": "sms", "wait": true}), "Music" => json!({"n": "music", "st": "starting"}), "Earphones" => json!({"n": "music", "bt": true, "solo": true, "bton": true}), "Wi-Fi" => json!({"n": "wifi", "on": self.d["wifi"][0], "ssid": self.d["wn"]}), "Sound" => json!({"n": "sound", "m": self.d["snd"]}), "Ringtone" => json!({"n": "ring"}), "Guard" => json!({"n": "guard", "on": self.d["guard"]}), "Answering" => json!({"n": "answer", "on": self.d["ans"]}), "Power" => json!({"n": "power"}), "Code" => json!({"n": "qr", "wait": true}), "Devices" => json!({"n": "details"}), "Assistant" => json!({"n": "voice", "s": "load"}), _ => json!({"n": "splash", "app": n}) };
                let splash = stub["n"] == "splash"; self.app = n.into(); self.loc = apps::Loc { show: true, ..Default::default() }; self.d["win"] = if splash { stub } else { self.kept.get(n).cloned().unwrap_or(stub) }; let r = [h.x, h.y - if self.page().is_some() { self.scroll / self.g.k } else { 0. }, h.w, h.h].map(|q| q * self.g.k); let m = json!({"op": "open", "n": n, "splash": splash, "r": [r[0] + self.g.ox, r[1] + self.g.oy + 54., r[2], r[3]]}); self.raise(); if splash { self.late = Some(m) } else { self.pend = Some(Instant::now()); say(m) } }
            _ => { if n.starts_with("limit") { say(json!({"op": "limit", "v": n[5..].parse::<i32>().unwrap_or(75)})) } else { say(json!({"op": "set", "k": n})) } } }
        self.dirty = true;
    }
    fn toast(&mut self, i: &str, t: &str, s: &str, sec: f32) { note(&mut self.g, i, t, s); self.note = Some((self.g.p.clone(), Instant::now() + std::time::Duration::from_secs_f32(sec))); self.dirty = true; }
    fn order(&mut self, m: J) {
        if let Some(v) = m["flip"].as_bool() { if v != self.flip && !self.hidden { self.turn.x = 0.; self.turn.goal = 1.; } self.flip = v; self.dirty = true; }
        if m["home"] == 1 { self.home(true) }
        if m["d"].is_object() { let a = self.d["mob"]["st"].as_str().unwrap_or("").to_string(); let mut was = std::mem::take(&mut self.d); self.d = m["d"].clone(); let ow = was["win"].take(); let nw = self.d["win"].take(); if was != self.d { self.stale = true; } else { self.old[4] = true; } self.d["win"] = nw; self.window(&ow); self.dirty = true;
            if self.own.elapsed().as_millis() > 2500 { self.vol = self.d["vol"].as_f64().unwrap_or(5.) as f32 / 10.; self.bri = ((self.d["bri"].as_f64().unwrap_or(220.) as f32 - 40.) / 560.).clamp(0., 1.).sqrt(); }
            let b = self.d["mob"]["st"].as_str().unwrap_or("").to_string(); let off = ["none", "bad", "pin", "puk"]; if !a.is_empty() && a != b { let op = self.d["mob"]["op"].as_str().unwrap_or("").to_string(); let te = self.d["mob"]["tech"].as_str().unwrap_or("").to_string(); match b.as_str() { "none" => self.toast(icons::INFO, "No SIM card", "", 4.), "pin" | "puk" => self.toast(icons::INFO, "The SIM card is locked", "", 8.), "bad" => self.toast(icons::INFO, "SIM card cannot be read", "take it out and put it in again", 8.), "on" if off.contains(&a.as_str()) || a != "reg" => self.toast(icons::INFO, &op, &format!("connected, {te}"), 4.), _ if off.contains(&a.as_str()) => self.toast(icons::INFO, "SIM card found", "looking for the network", 20.), _ => {} } } }
        if let Some(v) = m["vol"].as_f64() { self.vol = v as f32; self.old[3] = true; if self.sh.goal < 0.5 { volume(&mut self.g, v as f32); self.note = Some((self.g.p.clone(), Instant::now() + std::time::Duration::from_millis(1600))); } self.dirty = true; }
        if m["hide"] == 1 { self.hidden = true; self.f.down = false; self.press.clear(); self.pr.set(0.); self.sh.set(0.); self.note = None; self.late = None; self.pend = None; if self.d["win"]["n"] == "splash" { self.stack.retain(|q| *q != Page::Win); self.d["win"] = J::Null; self.top.goal = if self.stack.is_empty() { 0. } else { 1. } } if self.top.goal < 0.5 { self.stack.pop(); } self.top.set(if self.stack.is_empty() { 0. } else { 1. }); self.stale = true; say(json!({"op": "hidden"})); }
        if m["show"] == 1 { self.hidden = false; self.dirty = true; self.at.x = self.at.goal; self.turn.set(0.6); self.turn.goal = 1. }
        if m["stat"] == 1 { let s = self.stat; say(json!({"frames": s.0, "mean_ms": s.1 / s.0.max(1) as f32, "worst_ms": s.2, "slow": s.3, "gap": self.gaps.1, "late": self.gaps.2, "pre": self.loc.pre, "cand": self.loc.cand.len(), "text": self.loc.pw.chars().count(), "page": format!("{:?}", self.page()), "shade": self.sh.goal, "at": self.at.goal, "scroll": self.scroll, "hidden": self.hidden, "stack": self.stack.len()})); self.stat = (0, 0., 0., 0); self.gaps.1 = 0.; self.gaps.2 = 0; }
    }
}
/// The processor rests at a low speed, and the first pictures of a motion would come late. While a finger is there, and for a moment
/// after it, the four fast cores keep at least a middle speed; this program stays on them.
struct Fast { file: Option<String>, low: String, on: bool, until: Instant }
impl Fast {
    fn new(use_: bool) -> Self { let d = "/sys/devices/system/cpu/cpufreq/policy3"; let low = std::fs::read_to_string(format!("{d}/cpuinfo_min_freq")).unwrap_or_default().trim().to_string(); let ok = use_ && !low.is_empty();
        if ok { unsafe { let mut c: libc::cpu_set_t = std::mem::zeroed(); for i in 3..7 { libc::CPU_SET(i, &mut c) } libc::sched_setaffinity(0, std::mem::size_of_val(&c), &c); } } let f = Fast { file: ok.then(|| format!("{d}/scaling_min_freq")), low, on: false, until: Instant::now() }; f.put(false); f }
    fn put(&self, on: bool) { if let Some(f) = &self.file { let _ = std::fs::write(f, if on { "1900000" } else { &self.low }); } }
    fn touch(&mut self) { self.until = Instant::now() + std::time::Duration::from_millis(700); if !self.on { self.on = true; self.put(true) } }
    fn rest(&mut self) { if self.on && Instant::now() > self.until { self.on = false; self.put(false) } }
}
impl Drop for Fast { fn drop(&mut self) { self.put(false) } }
fn sample() -> J { json!({"bat": 62, "plug": true, "chg": true, "w": 7.7, "left": 5.2, "lim": 90, "wifi": [true, true], "wn": "Home", "hn": "My hotspot", "px": "on", "busy": "", "cl": ["Laptop", "Tablet"], "bt": "", "snd": "vibrate", "vol": 4, "bri": 220, "guard": false, "ans": true, "hello": false, "sms": 3, "wx": 2, "last": ["小明", "明天下午三点见面，好吗？"], "mob": {"st": "on", "bars": 3, "op": "Operator", "tech": "5G"}, "temp": 38, "cpu": 7,
    "apps": ["Assistant", "Antigravity", "WeChat", "Music", "Call", "SMS", "Camera", "Battery", "Earphones", "Sound", "Ringtone", "Answering", "Guard", "Power"], "hl": {"lv": 0, "cap": 94, "cyc": 697, "txt": "limit of 900 about June 2027"}, "hist": (0..97).map(|i| json!([1440 - i * 15, 50. + 30. * (i as f32 / 9.).sin(), (i as f32 / 9.).cos() > 0.])).collect::<Vec<_>>()}) }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let arg = |n: &str| a.iter().position(|q| q == n).and_then(|i| a.get(i + 1)).cloned();
    let mut g = Gfx::new(); g.k = arg("--size").and_then(|s| s.parse().ok()).map_or(0.95, |k: f32| (k + 0.03).clamp(0.6, 1.)); g.ox = 374. * (1. - g.k); g.oy = 333. * (1. - g.k);
    if a.iter().any(|q| q == "--tv" || q == "--cam") { let fb = raw(arg("--fb").as_deref().unwrap_or("/dev/fb0")).unwrap_or(-1); let t = arg("--touchfd").and_then(|s| s.parse().ok()).or_else(|| arg("--touch").and_then(|p| raw(&p))).unwrap_or(-1); return if a.iter().any(|q| q == "--cam") { cam::run(&arg, g, fb, t) } else { tv::run(&arg, g, fb, t) } }
    wall(&mut g); let w = g.p.clone(); let mut s = soft(&w); { let q = unsafe { std::slice::from_raw_parts_mut(s.data_mut().as_mut_ptr() as *mut u32, blit::N) }; blit::dim(q, 0.62); }
    // the dock and the card need the bright blur, the quick switches the dark one
    let soft_ = soft(&w); let test = arg("--fb"); let fb = raw(test.as_deref().unwrap_or("/dev/fb0")).unwrap_or(-1); let vib = if test.is_none() { vibrator() } else { None }; let n = Instant::now();
    let mut u = Ui { g, wall: w, soft: s, bright: soft_, py: pinyin::Pinyin::new(), kdown: n, krep: n, gaps: (n, 0., 0), d: json!({}), flip: arg("--flip").as_deref() == Some("1"), hidden: true, dirty: true, stale: true, base: None, grids: vec![], dock: None, shade_: None, body_: vec![], bgs: vec![], loc: apps::Loc { show: true, ..Default::default() }, wid: 0, gone: 0, seq: 0, from_: None, pend: None, late: None, app: String::new(), kept: Default::default(), rx: None, dots: None, note: None, at: Spring::new(0.), sh: Spring::new(0.), stack: vec![], top: Spring::new(0.), slide: false, org: (374., 333.), scroll: 0., sv: 0., press: String::new(), pr: Spring::new(0.), f: Finger { down: false, x0: 0., y0: 0., x: 0., y: 0., t: n, way: Way::Off, from: 0., hist: vec![], held: false }, vol: 0.5, bri: 0.5, own: n - std::time::Duration::from_secs(9), sent: (0, -1), out: vec![0; blit::N], tmp: vec![0; blit::N], fbuf: vec![0; 736 * 748], fb, vib, eff: -1, minute: 0, old: [true; 5], stat: (0, 0., 0., 0), turn: Spring::new(1.) };
    if arg("--shots").is_none() { u.d = json!({"mob": {}}); } u.prepare();
    if let Some(dir) = arg("--shots") { u.d = sample(); u.vol = 0.4; u.bri = 0.57; let wins = std::fs::read_to_string("wins.json").ok().and_then(|s| serde_json::from_str::<J>(&s).ok()).unwrap_or(J::Null); for (i, w) in wins.as_array().into_iter().flatten().enumerate() { u.home(true); u.d["win"] = w.clone(); if let Some(q) = w["loc"].as_str() { u.loc.who = q.into() } if let Some(q) = w["pw"].as_str() { u.loc.pw = q.into() } let v = |k: &str| -> Vec<String> { w[k].as_array().into_iter().flatten().filter_map(|q| q.as_str().map(String::from)).collect() }; u.loc.cn = w["kbcn"] == true; u.loc.nine = w["kb9"] == true; u.loc.pre = w["pre"].as_str().unwrap_or("").into(); u.loc.cand = v("cand"); u.loc.next = v("next"); u.loc.sym = w["sym"] == true; u.loc.more = w["more"].as_u64().unwrap_or(0) as usize; u.stale = true; u.stack = vec![Page::Win]; u.top.set(1.); u.prepare(); u.old[4] = true; let t = Instant::now(); u.draw(); println!("{} {:.1} ms", w["n"], t.elapsed().as_secs_f32() * 1e3); let mut p = Pixmap::new(W, H).unwrap(); p.data_mut().copy_from_slice(unsafe { std::slice::from_raw_parts(u.out.as_ptr() as *const u8, blit::N * 4) }); p.save_png(format!("{dir}/w{i:02}.png")).unwrap(); } u.stack.clear();
        for (i, f) in ["home", "home2", "shade", "settings", "battery", "hotspot", "middle"].iter().enumerate() { u.home(true); u.stale = true; u.prepare(); match i { 1 => u.at.set(1.), 2 => u.sh.set(1.), 3 => { u.stack = vec![Page::Settings]; u.top.set(1.) } 4 => { u.stack = vec![Page::Battery]; u.top.set(1.) } 5 => { u.stack = vec![Page::Hotspot]; u.top.set(1.) } 6 => { u.stack = vec![Page::Battery]; u.top.set(0.6) } _ => {} }
            let t = Instant::now(); u.draw(); let t1 = t.elapsed(); let t = Instant::now(); u.draw(); println!("{f}: first {:.1} ms, again {:.1} ms", t1.as_secs_f32() * 1e3, t.elapsed().as_secs_f32() * 1e3); let mut p = Pixmap::new(W, H).unwrap(); p.data_mut().copy_from_slice(unsafe { std::slice::from_raw_parts(u.out.as_ptr() as *const u8, blit::N * 4) }); p.save_png(format!("{dir}/{f}.png")).unwrap(); } return }
    let touch: RawFd = arg("--touchfd").and_then(|s| s.parse().ok()).or_else(|| arg("--touch").and_then(|p| raw(&p))).unwrap_or(-1);
    let abs = |c: u32| -> i32 { let mut b = [0i32; 6]; unsafe { libc::ioctl(touch, (0x80184540u32 + c) as _, b.as_mut_ptr()) }; b[0] };
    let (mut rx, mut ry) = (0i32, 0i32); let mut edge: Option<bool> = None; let mut lifted: Option<Instant> = None; let mut buf = Vec::<u8>::new(); let mut next = Instant::now(); let mut before = next; let mut stdin = std::io::stdin();
    let mut fast = Fast::new(arg("--slow").is_none());
    { let (tx, rx) = std::sync::mpsc::channel(); u.rx = Some(rx); let k = (u.g.k, u.g.ox, u.g.oy); std::thread::spawn(move || { let mut g = Gfx::bare(); (g.k, g.ox, g.oy) = k; for b in apps::BGS { g.clear(); apps::bg(&mut g, b); if tx.send((b, g.p.clone())).is_err() { return } } }); }
    let ms = std::time::Duration::from_millis; let mut quiet = Instant::now(); let mut beat = quiet; let mut slot = 0usize; let mut mt = [(-1i32, 0i32, 0i32, false); 10];
    loop {
        fast.rest(); let now = Instant::now(); if u.note.as_ref().is_some_and(|q| q.1 <= now) { u.note = None; u.dirty = true; }
        let calm = u.at.still() && u.sh.still() && u.top.still() && u.pr.still() && u.turn.still() && u.sv == 0. && (u.f.down || (u.scroll >= 0. && u.scroll <= u.smax())); let drag = u.f.down && !matches!(u.f.way, Way::None | Way::Off);
        let busy = !u.hidden && (u.dirty || !(calm || drag));
        let mut wait = if u.hidden { 60000 } else if busy { next.saturating_duration_since(now).as_micros() as i64 / 1000 } else { 60000 - (unsafe { libc::time(std::ptr::null_mut()) } % 60) * 1000 + 30 };
        let breathe = !u.hidden && u.stack.last() == Some(&Page::Win) && u.d["win"]["n"] == "voice" && matches!(u.d["win"]["s"].as_str(), Some("thinking" | "speaking")); if breathe && !busy { wait = wait.min(80) }
        if let Some(l) = lifted { wait = wait.min(l.saturating_duration_since(now).as_millis() as i64 + 1) } if u.pend.is_some() { wait = wait.min(300) } if u.f.down && u.press == "key|back" { wait = wait.min(30) } if fast.on { wait = wait.min(200) } if let Some(q) = &u.note { wait = wait.min(q.1.saturating_duration_since(now).as_millis() as i64 + 1) } if u.f.down && u.f.way == Way::None && !u.f.held && !u.hidden { wait = wait.min(20) }
        let mut p = [libc::pollfd { fd: if u.hidden { -1 } else { touch }, events: libc::POLLIN, revents: 0 }, libc::pollfd { fd: 0, events: libc::POLLIN, revents: 0 }]; unsafe { libc::poll(p.as_mut_ptr(), 2, wait as i32) };
        if p[1].revents != 0 { let mut b = [0u8; 65536]; let n = stdin.read(&mut b).unwrap_or(0); if n == 0 { return } buf.extend_from_slice(&b[..n]); while let Some(i) = buf.iter().position(|c| *c == 10) { let l: Vec<u8> = buf.drain(..=i).collect(); if let Ok(m) = serde_json::from_slice::<J>(&l) { let was = u.hidden; u.order(m); if was && !u.hidden { (rx, ry) = (abs(0), abs(1)); edge = None; lifted = None; mt = [(-1, 0, 0, false); 10]; slot = 0; u.f.down = false; quiet = Instant::now() + ms(420); drain(touch); } } } }      // the rest of a tap that closed a window does not belong to an icon below it
        let at = |u: &Ui, x: i32, y: i32| { let (a, b) = (x as f32 / 4095., y as f32 / 4095.); let (px, py) = if u.flip { (748. * a, 720. * b) } else { (748. * (1. - a), 720. * (1. - b) - 54.) }; ((px - u.g.ox) / u.g.k, (py - u.g.oy) / u.g.k) };
        if p[0].revents & (libc::POLLERR | libc::POLLNVAL | libc::POLLHUP) != 0 && test.is_none() { return }
        if !u.hidden && p[0].revents & libc::POLLIN != 0 { fast.touch(); let mut b = [0u8; 24 * 64]; let n = unsafe { libc::read(touch, b.as_mut_ptr() as _, b.len()) }; for e in b[..n.max(0) as usize].chunks_exact(24) { let t = u16::from_ne_bytes([e[16], e[17]]); let c = u16::from_ne_bytes([e[18], e[19]]); let v = i32::from_ne_bytes([e[20], e[21], e[22], e[23]]);
            match (t, c) { (3, 0x2f) => slot = v.clamp(0, 9) as usize, (3, 0x39) => { mt[slot].0 = v; mt[slot].3 = v >= 0 } (3, 0x35) => mt[slot].1 = v, (3, 0x36) => mt[slot].2 = v, (3, 0) => rx = v, (3, 1) => ry = v, (1, 330) => edge = Some(v != 0), (0, _) => { if mt.iter().filter(|m| m.0 >= 0).count() > 1 && u.f.down && edge.is_none() && u.press.starts_with("key|") | u.kdown.elapsed().lt(&ms(900)) { for i in 0..10 { if mt[i].3 { let (x, y) = at(&u, mt[i].1, mt[i].2); u.thumb(x, y) } } } for m in mt.iter_mut() { m.3 = false } let (x, y) = at(&u, rx, ry); match edge.take() { Some(true) => if lifted.take().is_some() { u.finger_move(x, y) } else if Instant::now() > quiet { u.finger_down(x, y) }, Some(false) => if u.f.down { lifted = Some(Instant::now() + ms(14)) }, None => if u.f.down && lifted.is_none() && u.f.way != Way::Off { u.finger_move(x, y) } } } _ => {} } } }
        if lifted.is_some_and(|l| Instant::now() >= l) { lifted = None; u.finger_up() }
        if u.f.down && u.f.way == Way::None && !u.f.held && lifted.is_none() && u.f.t.elapsed() > ms(480) { if let Some(n) = u.press.strip_prefix("sw|").filter(|n| matches!(*n, "Wi-Fi" | "Hotspot" | "Earphones" | "Sound")) { let id = format!("app|{n}"); u.f.held = true; let h = u.target(u.f.x0, u.f.y0); u.release(); u.act(&id, h); } }
        if u.late.is_some() && u.top.goal > 0.5 && u.top.x > 0.985 { if let Some(m) = u.late.take() { say(m); u.pend = Some(Instant::now()) } }      // apps that draw themselves take over when the motion is done
        if u.pend.is_some_and(|p| p.elapsed() > ms(2500)) { u.pend = None; if u.stack.last() == Some(&Page::Win) { u.slide = false; u.top.goal = 0.; u.dirty = true } }
        if u.f.down && u.press == "key|back" && lifted.is_none() && Instant::now() > u.krep { u.krep = Instant::now() + ms(75); u.key("back", 0., 0.) }
        if u.hidden { continue }
        if breathe && beat.elapsed() > ms(75) { beat = Instant::now(); u.loc.beat += 0.32; u.old[4] = true; u.dirty = true }
        if !u.dirty && clock().2 != u.minute { u.dirty = true }
        let calm = u.at.still() && u.sh.still() && u.top.still() && u.pr.still() && u.turn.still() && u.sv == 0. && (u.f.down || (u.scroll >= 0. && u.scroll <= u.smax())); if !u.dirty && (calm || drag) { if !u.f.down && (u.old[3] || u.shade_.is_none()) && u.pend.is_none() && u.stack.last() != Some(&Page::Win) { u.prep(true) } before = Instant::now(); next = before; continue }
        let t0 = Instant::now(); if t0 + std::time::Duration::from_micros(500) < next { continue }
        let dt = t0.duration_since(before).as_secs_f32().clamp(0.004, 0.034); before = t0; u.dirty = false; let w = if u.f.down { u.f.way } else { Way::Off };
        if w != Way::Pages { u.at.step(dt, 320.) } if w != Way::Shade { u.sh.step(dt, 340.) } if w != Way::Back { u.top.step(dt, 360.) } u.turn.step(dt, 260.); if u.top.goal < 0.5 && u.top.still() && !u.stack.is_empty() && w != Way::Back { u.stack.pop(); u.scroll = 0.; u.top.set(if u.stack.is_empty() { 0. } else { 1. }); }
        if !u.pr.still() { u.pr.step(dt, 900.); u.unpress(); if u.pr.still() && u.pr.goal == 0. { u.press.clear() } }
        if w != Way::Scroll { let m = u.smax(); if u.sv != 0. { u.scroll += u.sv * dt; u.sv *= (-3.2 * dt).exp(); if u.sv.abs() < 25. { u.sv = 0. } } let g = u.scroll.clamp(0., m); if g != u.scroll { u.sv *= 0.6; u.scroll += (g - u.scroll) * (1. - (-16. * dt).exp()); if (g - u.scroll).abs() < 0.6 { u.scroll = g; u.sv = 0. } } }
        if u.base.is_none() || u.stale || u.old[0] || clock().2 != u.minute { u.prepare(); }
        u.draw(); let t = t0.elapsed().as_secs_f32() * 1e3; let e = Instant::now(); let gap = e.duration_since(u.gaps.0).as_secs_f32() * 1e3; u.gaps.0 = e; if gap < 90. { u.gaps.1 = u.gaps.1.max(gap); if gap > 25. { u.gaps.2 += 1 } } u.stat.0 += 1; u.stat.1 += t; u.stat.2 = u.stat.2.max(t); if t > 16.6 { u.stat.3 += 1 } next = (next + std::time::Duration::from_micros(16667)).max(Instant::now());
    }
}
