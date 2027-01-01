//! What there is to see. Every function draws one picture and says where it can be tapped.
use crate::{gfx::*, icons::*};
use serde_json::Value as J;
use tiny_skia::*;
pub const DARK: C = C(17, 19, 28, 1.);
const CARD: u32 = 0x1c1f2b; const GREEN: u32 = 0x35d07f; const AMBER: u32 = 0xffb13d; const RED: u32 = 0xff5a5f; const BLUEL: u32 = 0xa9c4ff; const INK: u32 = 0x0f1f45;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page { Settings, Battery, Hotspot, Win }
#[derive(Clone, Debug)]
pub struct Hit { pub x: f32, pub y: f32, pub w: f32, pub h: f32, pub id: String }
pub struct Look<'a> { pub d: &'a J, pub press: &'a str, pub p: f32, pub vol: f32, pub bri: f32, pub loc: &'a crate::apps::Loc }
impl Look<'_> {
    fn s(&self, k: &str) -> &str { self.d[k].as_str().unwrap_or("") }
    fn n(&self, k: &str) -> f64 { self.d[k].as_f64().unwrap_or(0.) }
    fn b(&self, k: &str) -> bool { self.d[k].as_bool().unwrap_or(false) }
    pub fn at(&self, id: &str) -> f32 { if self.press == id { self.p } else { 0. } }
    pub fn proxy_on(&self) -> bool { matches!(self.s("px"), "on" | "asleep" | "waiting") }
    fn hot(&self) -> String { let n = self.d["cl"].as_array().map_or(0, |a| a.len()); let q = self.s("busy"); if !q.is_empty() { return q.into() } match self.s("px") { "on" => match n { 0 => "On, no device".into(), 1 => "1 device".into(), _ => format!("{n} devices") }, "asleep" => "Sleeping".into(), "waiting" => "Starting…".into(), "stopping" => "Stopping…".into(), _ => "Off".into() } }
    fn wifi(&self) -> String { if self.d["wifi"][1] == true { let n = self.s("wn"); if n.is_empty() { "Connected".into() } else { n.into() } } else if self.d["wifi"][0] == true { "Not connected".into() } else { "Off".into() } }
    fn snd(&self) -> (&'static str, &'static str) { match self.s("snd") { "vibrate" => (VIB, "Vibrate"), "silent" => (MUTE, "Silent"), _ => (BELL, "Sound on") } }
}
pub fn clock() -> (String, String, i64) {
    let mut t: libc::tm = unsafe { std::mem::zeroed() }; let n = unsafe { libc::time(std::ptr::null_mut()) }; unsafe { libc::localtime_r(&n, &mut t); }
    let d = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"][t.tm_wday as usize]; let m = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"][t.tm_mon as usize];
    (format!("{:02}:{:02}", t.tm_hour, t.tm_min), format!("{d}, {} {m}", t.tm_mday), n / 60)
}
fn hills(v: &[(f32, f32)]) -> Path { let mut b = PathBuilder::new(); b.move_to(v[0].0, v[0].1); for q in v[1..].chunks(3) { b.cubic_to(q[0].0, q[0].1, q[1].0, q[1].1, q[2].0, q[2].1) } b.line_to(760., 740.); b.line_to(-10., 740.); b.close(); b.finish().unwrap() }
/// dusk: the sun between layers of hills
pub fn wall(g: &mut Gfx) {
    let k = (g.k, g.ox, g.oy); (g.k, g.ox, g.oy) = (1., 0., 0.); let r = PathBuilder::from_rect(Rect::from_xywh(0., 0., W as f32, H as f32).unwrap()); g.grad(&r, (0., 0.), (0., 560.), hex(0x1d2a4a), hex(0xd9825e)); g.glow(585., 390., 330., hex(0xffd59a).a(0.75)); g.disc(585., 382., 46., hex(0xfff0cf));
    for (v, a, b) in [([(-10., 420.), (130., 330.), (240., 400.), (360., 372.), (500., 340.), (600., 420.), (760., 366.)], 0x8c5a6e, 0x5b4263), ([(-10., 480.), (120., 470.), (210., 400.), (340., 452.), (480., 505.), (620., 420.), (760., 470.)], 0x584060, 0x33305a), ([(-10., 540.), (160., 480.), (300., 570.), (430., 545.), (560., 520.), (660., 570.), (760., 530.)], 0x2c2b52, 0x14172f)] { g.grad(&hills(&v), (0., 360.), (0., 700.), hex(a), hex(b)); } (g.k, g.ox, g.oy) = k;
}
fn tone(p: f64) -> C { hex(if p <= 15. { RED } else if p <= 30. { AMBER } else { GREEN }) }
/// the top line: the app (a tap goes back), the time, the state
pub fn bar(g: &mut Gfx, l: &Look, name: &str, ink: C) { if !name.is_empty() { g.icon(BACK, 40., 34., 28., ink.a(1. - 0.5 * l.at("back"))); g.text(name, 58., 43., 27., 650, ink.a(1. - 0.5 * l.at("back")), A::L, 224.); } g.text(&clock().0, 338., 43., 26., 700, ink, A::M, 100.); status(g, l, false, ink) }
/// the strip where a finger pulls the app away
pub fn grip(g: &mut Gfx, ink: C) { g.rr(284., 694., 180., 7., 3.5, ink) }
/// the line at the top: signal, Wi-Fi, battery
pub fn status(g: &mut Gfx, l: &Look, time: bool, ink: C) {
    if time { g.text(&clock().0, 36., 44., 28., 600, ink, A::L, 200.); }
    let p = l.n("bat"); let mut x = 640.; g.rr(x, 18., 66., 34., 17., ink.a(0.22)); let w = 66. * p as f32 / 100.; if w > 4. { let r = squircle(x, 18., 66., 34., 17.); let mut m = Mask::new(g.p.width(), g.p.height()).unwrap(); m.fill_path(&r, FillRule::Winding, true, g.t()); let mut q = Paint::default(); let c = tone(p); q.set_color_rgba8(c.0, c.1, c.2, 255); let t = g.t(); g.p.fill_rect(Rect::from_xywh(x, 18., w, 34.).unwrap(), &q, t, Some(&m)); }
    g.text(&format!("{p:.0}"), x + if l.b("plug") { 40. } else { 33. }, 44., 24., 700, ink, A::M, 70.); if l.b("plug") { g.icon(BOLT, x + 15., 35., 20., ink); }
    if l.d["wifi"][0] == true { x -= 26.; g.icon(WIFI, x, 35., 32., ink.a(if l.d["wifi"][1] == true { 1. } else { 0.35 })); x -= 24.; }
    if l.proxy_on() { x -= 20.; g.icon(SHARE, x, 35., 28., ink); x -= 20.; }
    if l.s("snd") == "vibrate" || l.s("snd") == "silent" { x -= 18.; g.icon(l.snd().0, x, 35., 27., ink); x -= 20.; }
    let m = &l.d["mob"]; let st = m["st"].as_str().unwrap_or(""); let sim = st == "on" || st == "reg"; let bars = m["bars"].as_i64().unwrap_or(0); x -= 4.;
    for i in 0..4 { let h = 9. + i as f32 * 5.; g.rr(x - 32. + i as f32 * 8.5, 48. - h, 6., h, 2., ink.a(if sim && (i as i64) < bars { 1. } else { 0.28 })); } x -= 40.;
    g.text(match st { "none" => "No SIM", "pin" | "puk" => "SIM locked", "bad" => "SIM error", "asleep" => "Asleep", _ if sim => m["tech"].as_str().unwrap_or(""), _ => "Searching" }, x, 44., 23., 700, ink.a(if sim { 1. } else { 0.7 }), A::R, 130.);
}
pub fn app_look(n: &str) -> (&'static str, u32, u32) {
    match n { "Call" => (CALL, 0x3fdc84, 0x11a15a), "SMS" => (CHAT, 0x57a7ff, 0x2766f0), "Assistant" => (SPARK, 0x7c6bff, 0x3d8bff), "Camera" => (CAM, 0xffb85a, 0xf2743c), "WeChat" => (SMILE, 0x4fe07a, 0x12b04a), "Antigravity" => (PLANET, 0x7f8bff, 0x3a3fb8), "Music" => (NOTE, 0xff5fa2, 0xb23cff), "Earphones" => (HEAD, 0x27c4c9, 0x0f7fae), "Battery" => (BATT, 0x43d68a, 0x128a63),
        "English" => (BOOK, 0xffcf5a, 0xe8553d), "YouTube" => (PLAY, 0xff6a5a, 0xc9213a), "TV" => (TV, 0xff7a5c, 0xc2309a), "Settings" => (GEAR, 0x8a94ab, 0x4d566d), "Hotspot" => (SHARE, 0x5b8cff, 0x3150d8), "Wi-Fi" => (WIFI, 0x46b4ff, 0x1f6fe0), "Guard" => (SHIELD, 0xff9860, 0xe0523d), "Ringtone" => (NOTE, 0xffc74a, 0xf08a1c), "Sound" => (BELL, 0xffc74a, 0xf08a1c), "Power" => (POWER, 0xff6a75, 0xc02c4a), "Answering" => (CALL, 0x5aa0ff, 0x5b45e0), _ => (INFO, 0x8a94ab, 0x4d566d) }
}
fn app(g: &mut Gfx, l: &Look, n: &str, x: f32, y: f32, name: bool, id: &str) -> Hit {
    let (i, a, b) = app_look(n); let q = 1. - 0.10 * l.at(id); let s = if name { 96. } else { 82. } * q; let (x0, y0) = (x - s / 2., y + 52. - s / 2.);
    g.grad(&squircle(x0, y0, s, s, 32. * q), (x0, y0), (x0 + s, y0 + s), hex(a), hex(b)); g.rr(x0 + 3., y0 + 3., s - 6., s * 0.42, 29. * q, WHITE.a(0.14)); if l.at(id) > 0. { g.rr(x0, y0, s, s, 32. * q, C(0, 0, 0, 0.22 * l.at(id))); } g.icon(i, x, y + 52., s * 0.56, WHITE);
    let c = match n { "SMS" => l.n("sms"), "WeChat" => l.n("wx"), _ => 0. } as i64; if c > 0 { let t = c.min(99).to_string(); let w = 36. + 11. * (t.len() - 1) as f32; g.rr(x + 60. - w, y - 10., w, 36., 18., hex(0xff4d5e)); g.text(&t, x + 60. - w / 2., y + 17., 24., 700, WHITE, A::M, 60.); }
    if n == "Guard" && l.b("guard") || n == "Answering" && l.b("ans") { g.rr(x + 34., y - 2., 22., 22., 11., hex(0x0d0f1f)); g.rr(x + 37., y + 1., 16., 16., 8., hex(GREEN)); }
    if name { g.text(label(n), x, y + 104. + 27., 24., 600, WHITE, A::M, 180.); }
    Hit { x: x - 80., y: y - 8., w: 160., h: if name { 148. } else { 120. }, id: id.into() }
}
pub const DOCK: [&str; 4] = ["Call", "SMS", "WeChat", "Assistant"];
pub const WAVE: [&str; 6] = ["Call", "SMS", "WeChat", "Assistant", "Music", "Camera"];
pub fn grid(d: &J) -> Vec<Vec<String>> {
    let have: Vec<&str> = d["apps"].as_array().map(|a| a.iter().filter_map(|q| q.as_str()).collect()).unwrap_or_default();
    ["English", "TV", "YouTube", "Music", "Camera", "Antigravity", "Wi-Fi", "Hotspot", "Battery", "Settings", "Earphones", "Sound", "Ringtone", "Guard", "Answering", "Power"].iter().filter(|n| matches!(**n, "Wi-Fi" | "Hotspot" | "Settings" | "Battery") || have.contains(n)).map(|n| n.to_string()).collect::<Vec<_>>().chunks(12).map(|c| c.to_vec()).collect()
}
pub fn base(g: &mut Gfx, l: &Look, wall: &Pixmap, soft: &Pixmap, empty: bool) -> Vec<Hit> {
    g.p.data_mut().copy_from_slice(wall.data()); let c = clock(); let call = !l.s("call").is_empty(); g.frost(soft, 24., 566., 700., 104., 38., C(12, 13, 20, 0.62)); if !empty { bar(g, l, "", WHITE); if call { g.rr(24., 8., 250., 52., 26., hex(0x18a058)); g.icon(CALL, 54., 34., 28., WHITE); g.text("Back to the call", 76., 43., 23., 650, WHITE, A::L, 190.); return vec![Hit { x: 0., y: 0., w: 290., h: 74., id: "app|Call".into() }] } { let q: Vec<&str> = c.1.split([',', ' ']).filter(|q| !q.is_empty()).collect(); g.text(&format!("{} {} {}", &q[0][..3], q[1], &q[2][..3]), 34., 43., 25., 650, WHITE.a(0.92), A::L, 250.); } return vec![] }
    status(g, l, false, WHITE); g.text(&c.0, 374., 250., 168., 300, WHITE, A::M, 640.); g.text(&c.1, 374., 306., 31., 600, WHITE.a(0.92), A::M, 600.); let s0 = (g.ox, g.oy); g.ox -= 191. * g.k; g.oy += 286. * g.k; let v = pill(g, l, soft); (g.ox, g.oy) = s0; v.into_iter().map(|h| Hit { x: h.x - 191., y: h.y + 286., ..h }).collect()
}
/// battery, or the call that goes on
fn pill(g: &mut Gfx, l: &Look, soft: &Pixmap) -> Vec<Hit> {
    g.frost(soft, 418., 74., 294., 88., 30., C(20, 24, 40, 0.38)); let p = l.n("bat"); g.arc(464., 118., 27., 0., 360., 6., WHITE.a(0.18)); if p > 0. { g.arc(464., 118., 27., -90., -90. + 3.6 * p as f32, 6., tone(p)); } g.icon(if l.b("plug") { BOLT } else { BATT }, 464., 118., 26., WHITE);
    if !l.s("call").is_empty() { g.rr(418., 74., 294., 88., 30., hex(0x18a058)); g.icon(CALL, 464., 118., 44., WHITE); g.text(if l.s("call") == "active" || l.s("call") == "held" { "In a call" } else { "Calling…" }, 506., 111., 24., 650, WHITE, A::L, 195.); g.text("tap to return", 506., 142., 23., 500, WHITE.a(0.9), A::L, 195.);
        return vec![Hit { x: 418., y: 74., w: 294., h: 88., id: "app|Call".into() }] }
    let (w, lim) = (l.n("w"), l.n("lim")); let hm = |h: f64| if h < 1. { format!("{:.0} min", h * 60.) } else { format!("{} h {:02}", h as i64, (h.fract() * 60.) as i64) };
    let (a, b) = if l.b("chg") { ("Charging", if w > 0.3 && lim > p { format!("{lim:.0} % in {}", hm((lim - p) * 0.134 / w)) } else { format!("{w:.1} W") }) } else if l.b("plug") { ("On the cable", format!("stays below {lim:.0} %")) } else { ("Battery", format!("{} left", hm(l.n("left")))) };
    g.text(a, 506., 111., 24., 650, WHITE, A::L, 195.); g.text(&b, 506., 142., 23., 500, WHITE.a(0.8), A::L, 195.);
    vec![Hit { x: 418., y: 74., w: 294., h: 88., id: "app|Battery".into() }]
}
pub fn dots(g: &mut Gfx, n: usize, at: f32) { for i in 0..n { let o = (1. - (at - i as f32).abs()).clamp(0., 1.); let w = 10. + 14. * o; g.rr(374. + (i as f32 - (n as f32 - 1.) / 2.) * 30. - w / 2., 541., w, 10., 5., WHITE.a(0.4 + 0.6 * o)); } }
pub fn icons(g: &mut Gfx, l: &Look, a: &[String]) -> Vec<Hit> { a.iter().enumerate().map(|(i, n)| app(g, l, n, 106. + (i % 4) as f32 * 179., 78. + (i / 4) as f32 * 152., true, &format!("app|{n}"))).collect() }
pub fn dock(g: &mut Gfx, l: &Look) -> Vec<Hit> { let have = |n: &str| l.d["apps"].as_array().is_some_and(|a| a.iter().any(|q| q == n)); let mut v: Vec<Hit> = DOCK.iter().filter(|n| have(n)).enumerate().map(|(i, n)| { let mut h = app(g, l, n, 104. + i as f32 * 134., 566., false, &format!("app|{n}")); (h.x, h.y, h.w, h.h) = (37. + i as f32 * 134., 560., 134., 112.); h }).collect();
    let q = l.at("apps|"); for a in 0..9 { g.disc(618. + (a % 3) as f32 * 22., 596. + (a / 3) as f32 * 22., 6.5 - 1.5 * q, WHITE.a(1. - 0.3 * q)) } v.push(Hit { x: 573., y: 560., w: 150., h: 112., id: "apps|".into() }); grip(g, WHITE.a(0.85)); v }
fn tile(g: &mut Gfx, l: &Look, i: &str, t: &str, s: &str, x: f32, y: f32, on: bool, id: &str, v: &mut Vec<Hit>) {
    let (a, b) = (format!("sw|{id}"), format!("app|{id}")); let q = l.at(&a).max(l.at(&b)); let (bg, f) = if on { (hex(BLUEL), hex(INK)) } else { (WHITE.a(0.12), WHITE) };
    g.rr(x + 4. * q, y + 3. * q, 344. - 8. * q, 98. - 6. * q, 36., bg); g.rr(x + 13., y + 13., 72., 72., 36., if on { hex(0x2453b8) } else { WHITE.a(0.12) }); g.icon(i, x + 49., y + 49., 40., WHITE);
    g.text(t, x + 100., y + 45., 27., 650, f, A::L, 232.); g.text(s, x + 100., y + 76., 23., 500, f.a(0.76), A::L, 232.); v.push(Hit { x, y, w: 96., h: 98., id: a }); v.push(Hit { x: x + 96., y, w: 248., h: 98., id: b });
}
pub const SLIDE: [(f32, &str); 2] = [(424., "bri"), (502., "vol")];
pub fn shade(g: &mut Gfx, l: &Look) -> Vec<Hit> {
    g.clear(); let mut v = vec![]; status(g, l, true, WHITE);
    let on = l.d["wifi"][0] == true; tile(g, l, WIFI, "Wi-Fi", &l.wifi(), 24., 72., on, "Wi-Fi", &mut v); tile(g, l, SHARE, "Hotspot", &l.hot(), 380., 72., l.proxy_on(), "Hotspot", &mut v);
    let e = l.s("bt"); tile(g, l, HEAD, "Earphones", if e.is_empty() { "Not connected" } else { e }, 24., 182., !e.is_empty(), "Earphones", &mut v); let (i, t) = l.snd(); tile(g, l, i, "Sound", t, 380., 182., l.s("snd") == "ring", "Sound", &mut v);
    for (k, (i, n, id, on)) in [(CALL, "Answering", "sw|ans", l.b("ans")), (MIC, "“Hello”", "sw|hello", l.b("hello")), (SHIELD, "Guard", "sw|guard", l.b("guard")), (GEAR, "Settings", "app|Settings", false), (POWER, "Power", "app|Power", false)].iter().enumerate() {
        let x = 74. + k as f32 * 150.; let r = 41. - 4. * l.at(id); g.rr(x - r, 335. - r, 2. * r, 2. * r, r, if *on { hex(BLUEL) } else { WHITE.a(0.12) }); g.icon(i, x, 335., 40., if *on { hex(INK) } else { WHITE }); g.text(n, x, 404., 23., 500, WHITE.a(0.85), A::M, 148.); v.push(Hit { x: x - 70., y: 288., w: 140., h: 124., id: id.to_string() });
    }
    for ((y, _), (i, q)) in SLIDE.iter().zip([(SUN, l.bri), (if l.vol > 0. { VOL } else { MUTE }, l.vol)]) { g.rr(24., *y, 700., 66., 33., WHITE.a(0.12)); let w = 66. + 634. * q.clamp(0., 1.); g.rr(24., *y, w, 66., 33., hex(BLUEL)); g.icon(i, 58., y + 33., 36., hex(INK)); }
    let q = &l.d["last"]; let wx = l.n("wx") as i64; let sms = l.n("sms") as i64;
    let (i, c, t, s, id) = if sms > 0 && !q.is_null() { (CHAT, 0x2766f0, q[0].as_str().unwrap_or("").to_string(), q[1].as_str().unwrap_or("").to_string(), "app|SMS") } else if wx > 0 { (SMILE, 0x12b04a, "WeChat".into(), if wx == 1 { "1 new message".into() } else { format!("{wx} new messages") }, "app|WeChat") } else { ("", 0, String::new(), String::new(), "") };
    if id.is_empty() { g.text("No new messages", 374., 626., 24., 500, WHITE.a(0.55), A::M, 500.); } else { g.rr(24., 582., 700., 76., 30., WHITE.a(0.12 + 0.1 * l.at(id))); g.rr(38., 594., 52., 52., 26., hex(c)); g.icon(i, 64., 620., 32., WHITE); g.text(&t, 106., 615., 24., 650, WHITE, A::L, 560.); g.text(&s, 106., 645., 23., 500, WHITE.a(0.8), A::L, 590.); v.push(Hit { x: 24., y: 582., w: 700., h: 76., id: id.into() }); } v
}
fn card(g: &mut Gfx, x: f32, y: f32, w: f32, h: f32) { g.rr(x, y, w, h, 32., hex(CARD)); }
pub const TOP: f32 = 76.;
/// status line, arrow and name of a page; what is scrolled ends below it
pub fn head(g: &mut Gfx, l: &Look, t: &str) -> Vec<Hit> {
    let k = g.t(); let (w, h) = (g.p.width() as f32, TOP * g.k + g.oy); let _ = k; let mut q = Paint::default(); q.set_color_rgba8(DARK.0, DARK.1, DARK.2, 255); g.p.fill_rect(Rect::from_xywh(0., 0., w, h).unwrap(), &q, Transform::identity(), None);
    bar(g, l, t, WHITE); vec![Hit { x: 0., y: 0., w: 300., h: 76., id: "back".into() }]
}
pub fn title(p: Page) -> &'static str { match p { Page::Settings => "Settings", Page::Battery => "Battery", Page::Hotspot => "Hotspot", Page::Win => "" } }
enum K { Go, Sw(bool), Info(String) }
fn list(g: &mut Gfx, l: &Look, r: Vec<(&str, u32, String, String, K, String, String)>) -> (Pixmap, Vec<Hit>) {
    let n = r.len() as f32; let tall = ((TOP + 6. + n * 106. + 24.) * g.k + g.oy).max(H as f32) as u32; let old = g.blank(W, tall); g.p.fill(Color::from_rgba8(DARK.0, DARK.1, DARK.2, 255)); let mut v = vec![];
    for (i, (ic, c, t, s, k, go, sw)) in r.into_iter().enumerate() { let y = TOP + 6. + i as f32 * 106.; let q = l.at(&go); g.rr(20., y, 708., 98., 30., if q > 0. { C(28 + (20. * q) as u8, 31 + (20. * q) as u8, 43 + (24. * q) as u8, 1.) } else { hex(CARD) }); g.rr(36., y + 15., 68., 68., 24., hex(c)); g.icon(ic, 70., y + 49., 40., WHITE);
        let m = if matches!(k, K::Sw(_)) { 440. } else if let K::Info(_) = k { 330. } else { 540. }; g.text(&t, 124., if s.is_empty() { y + 59. } else { y + 45. }, 29., 600, WHITE, A::L, m); if !s.is_empty() { g.text(&s, 124., y + 77., 23., 500, WHITE.a(0.66), A::L, m); }
        match k { K::Go => g.icon(GO, 698., y + 49., 32., WHITE.a(0.45)), K::Info(x) => { g.text(&x, 706., y + 59., 26., 500, WHITE.a(0.75), A::R, 240.); } K::Sw(on) => { let p = l.at(&sw); g.rr(604., y + 21., 104., 56., 28., if on { hex(BLUEL) } else { WHITE.a(0.18) }); let r = 21. + 3. * p; let x = if on { 679. } else { 633. }; g.rr(x - r, y + 49. - r, 2. * r, 2. * r, r, if on { hex(INK) } else { WHITE.a(0.85) }); v.push(Hit { x: 584., y, w: 144., h: 98., id: sw }); } }
        if !go.is_empty() { v.push(Hit { x: 20., y, w: 708., h: 98., id: go }); } }
    (std::mem::replace(&mut g.p, old), v)
}
pub fn body(g: &mut Gfx, l: &Look, p: Page) -> (Pixmap, Vec<Hit>) {
    let s = |q: &str| q.to_string();
    match p {
        Page::Settings => { let e = l.s("bt"); list(g, l, vec![
            (WIFI, 0x2f7bea, s("Wi-Fi"), l.wifi(), K::Sw(l.d["wifi"][0] == true), s("app|Wi-Fi"), s("sw|Wi-Fi")), (SHARE, 0x4463dd, s("Hotspot"), l.hot(), K::Sw(l.proxy_on()), s("app|Hotspot"), s("sw|Hotspot")), (HEAD, 0x1494a8, s("Earphones"), s(if e.is_empty() { "Not connected" } else { e }), K::Go, s("app|Earphones"), s("")),
            (l.snd().0, 0xe0901f, s("Sound"), s(l.snd().1), K::Go, s("app|Sound"), s("")), (NOTE, 0xd86a2c, s("Ringtone"), s("for calls"), K::Go, s("app|Ringtone"), s("")), (BATT, 0x1f9d6c, s("Battery"), format!("{:.0} %, charges to {:.0} %", l.n("bat"), l.n("lim")), K::Go, s("app|Battery"), s("")),
            (CALL, 0x5b5be0, s("Answering"), s("the assistant takes calls"), K::Sw(l.b("ans")), s("app|Answering"), s("sw|ans")), (MIC, 0x7a55d8, s("“Hello”"), s("wake the assistant by voice"), K::Sw(l.b("hello")), s("sw|hello"), s("sw|hello")), (SHIELD, 0xd8553d, s("Guard"), s("watches the home"), K::Sw(l.b("guard")), s("app|Guard"), s("sw|guard")),
            (POWER, 0xc23a50, s("Power"), s("off, restart"), K::Go, s("app|Power"), s("")), (INFO, 0x5a6480, s("Temperature"), s(""), K::Info(format!("{:.0} °C", l.n("temp"))), s(""), s("")), (INFO, 0x5a6480, s("Processor"), s(""), K::Info(format!("{:.0} % busy", l.n("cpu"))), s(""), s(""))]) }
        Page::Hotspot => { let mut r = vec![(SHARE, 0x4463dd, s(if l.s("hn").is_empty() { "Hotspot" } else { l.s("hn") }), l.hot(), K::Sw(l.proxy_on()), s("sw|Hotspot"), s("sw|Hotspot")), (QR, 0x2f7bea, s("Code for guests"), s("scan it to join"), K::Go, s("open|Code"), s("")), (INFO, 0x1494a8, s("Data and devices"), s("today, this month, address"), K::Go, s("open|Devices"), s(""))];
            for d in l.d["cl"].as_array().into_iter().flatten() { r.push((WIFI, 0x5a6480, s(d.as_str().unwrap_or("Device")), s("connected"), K::Info(s("")), s(""), s(""))); } list(g, l, r) }
        Page::Battery => battery(g, l), Page::Win => unreachable!(),
    }
}
fn battery(g: &mut Gfx, l: &Look) -> (Pixmap, Vec<Hit>) {
    let tall = ((TOP + 660.) * g.k + g.oy) as u32; let old = g.blank(W, tall); g.p.fill(Color::from_rgba8(DARK.0, DARK.1, DARK.2, 255)); let mut v = vec![]; let p = l.n("bat"); let c = tone(p); let y = TOP + 6.;
    card(g, 20., y, 274., 262.); g.arc(157., y + 118., 86., 130., 410., 18., WHITE.a(0.10)); if p > 0. { g.arc(157., y + 118., 86., 130., 130. + 2.8 * p as f32, 18., c); } g.text(&format!("{p:.0}"), 157., y + 140., 72., 600, WHITE, A::M, 200.); g.text("%", 157., y + 178., 26., 500, WHITE.a(0.7), A::M, 100.);
    let w = l.n("w"); g.text(&if l.b("chg") { format!("Charging, {w:.1} W") } else if l.b("plug") { "On the cable".into() } else { format!("Uses {:.1} W", -w.min(0.)) }, 157., y + 240., 24., 500, if l.b("chg") { hex(GREEN) } else { WHITE.a(0.8) }, A::M, 256.);
    let h = &l.d["hl"]; let lv = h["lv"].as_i64().unwrap_or(-1); let (t, k) = match lv { 0 => ("Healthy", GREEN), 1 => ("Getting weak", AMBER), 2 => ("Weak", 0xff8540), 3 => ("Worn out", RED), _ => ("Not known yet", 0x8a94ab) };
    card(g, 306., y, 422., 126.); g.rr(326., y + 28., 70., 70., 35., hex(k).a(0.20)); g.icon(HEART, 361., y + 64., 40., hex(k)); g.text(t, 414., y + 58., 33., 650, WHITE, A::L, 300.); g.text(&format!("{:.0} % of new capacity", h["cap"].as_f64().unwrap_or(0.)), 414., y + 92., 24., 500, WHITE.a(0.72), A::L, 300.);
    let cy = h["cyc"].as_f64().unwrap_or(0.) as f32; card(g, 306., y + 136., 422., 126.); g.text("Full cycles", 330., y + 180., 25., 500, WHITE.a(0.75), A::L, 240.); g.text(&format!("{cy:.0}"), 704., y + 182., 34., 650, WHITE, A::R, 120.); g.rr(330., y + 200., 374., 14., 7., WHITE.a(0.12)); g.rr(330., y + 200., (374. * cy / 900.).clamp(14., 374.), 14., 7., hex(0x6ea0ff)); g.text(h["txt"].as_str().unwrap_or(""), 330., y + 245., 23., 500, WHITE.a(0.65), A::L, 374.);
    let y = y + 272.; card(g, 20., y, 708., 106.); g.text("Charge up to", 46., y + 47., 28., 600, WHITE, A::L, 300.); g.text("less is gentler", 46., y + 80., 23., 500, WHITE.a(0.66), A::L, 330.); g.rr(420., y + 18., 288., 70., 35., WHITE.a(0.10));
    for (x, n) in [(420., 75), (564., 90)] { let on = l.n("lim") as i64 == n; let id = format!("sw|limit{n}"); if on || l.at(&id) > 0. { g.rr(x, y + 18., 144., 70., 35., hex(BLUEL).a(if on { 1. } else { 0.3 })); } g.text(&format!("{n} %"), x + 72., y + 63., 28., 650, if on { hex(INK) } else { WHITE }, A::M, 130.); v.push(Hit { x, y, w: 144., h: 106., id }); }
    let y = y + 116.; card(g, 20., y, 708., 228.); g.text("Last 24 hours", 46., y + 42., 25., 600, WHITE, A::L, 300.); g.text("green: charging", 702., y + 42., 23., 500, WHITE.a(0.6), A::R, 300.); let (x0, w, yb, hh) = (46., 656., y + 206., 140.);
    for q in [0., 0.5, 1.] { g.rr(x0, yb - hh * q, w, 1.5, 0.7, WHITE.a(0.12)); } let e: Vec<(f32, f32, bool)> = l.d["hist"].as_array().into_iter().flatten().map(|q| (q[0].as_f64().unwrap_or(0.) as f32, q[1].as_f64().unwrap_or(0.) as f32, q[2] == true)).collect();
    for a in e.windows(2) { if a[0].0 - a[1].0 > 60. { continue } let f = |q: &(f32, f32, bool)| (x0 + w * (1. - q.0 / 1440.).clamp(0., 1.), yb - hh * q.1 / 100.); let (p, q) = (f(&a[0]), f(&a[1])); let k = hex(if a[1].2 { GREEN } else { 0x6ea0ff }); let mut b = PathBuilder::new(); b.move_to(p.0, yb); b.line_to(p.0, p.1); b.line_to(q.0, q.1); b.line_to(q.0, yb); b.close(); if let Some(z) = b.finish() { g.fill(&z, k.a(0.20)); } let mut b = PathBuilder::new(); b.move_to(p.0, p.1); b.line_to(q.0, q.1); if let Some(z) = b.finish() { g.line(&z, 4., k, Transform::identity()); } }
    (std::mem::replace(&mut g.p, old), v)
}
pub fn note(g: &mut Gfx, i: &str, t: &str, s: &str) { g.clear(); g.rr(84., 24., 580., 96., 40., C(38, 43, 60, 0.98)); g.icon(i, 136., 72., 44., hex(BLUEL)); g.text(t, 178., if s.is_empty() { 82. } else { 66. }, 28., 650, WHITE, A::L, 460.); if !s.is_empty() { g.text(s, 178., 98., 23., 500, WHITE.a(0.75), A::L, 460.); } }
pub fn volume(g: &mut Gfx, v: f32) { g.clear(); g.rr(84., 24., 580., 84., 42., C(38, 43, 60, 0.98)); g.icon(if v > 0. { VOL } else { MUTE }, 132., 66., 40., WHITE); g.rr(176., 58., 450., 16., 8., WHITE.a(0.2)); if v > 0. { g.rr(176., 58., 450. * v, 16., 8., hex(BLUEL)); } }

/// the row that rises under the finger; x = where the finger is, a = how far it is up
pub fn wave(g: &mut Gfx, x: f32, a: f32, names: &[&str], sel: Option<usize>) { g.clear(); let top = |q: f32| 574. - 150. * a * (-((q - x) / 190.).powi(2)).exp() + 190. * (1. - a); let mut b = PathBuilder::new(); b.move_to(-30., 780.); let mut q = -30.; while q <= 780. { b.line_to(q, top(q) - 34.); q += 12. } b.line_to(780., 780.); b.close(); g.fill(&b.finish().unwrap(), C(16, 17, 23, 0.985)); let n = names.len() as f32;
    for (i, m) in names.iter().enumerate() { let c = 374. + (i as f32 - (n - 1.) / 2.) * (640. / n.max(1.)).min(130.); let near = a * (-((c - x) / 120.).powi(2)).exp(); let s = 74. + 34. * near; let y = top(c) + 42.; let (ic, d, e) = app_look(m); g.grad(&squircle(c - s / 2., y - s / 2., s, s, s * 0.33), (c, y - s / 2.), (c, y + s / 2.), hex(d), hex(e)); g.icon(ic, c, y, s * 0.56, WHITE); if sel == Some(i) { let w = if *m == "Assistant" { 170. } else { 150. }; g.rr(c - w / 2., y - s / 2. - 62., w, 48., 24., WHITE); g.text(label(m), c, y - s / 2. - 29., 26., 700, hex(0x1b1c20), A::M, w); } } grip(g, WHITE.a(0.85)); }
/// a notice below the app
pub fn strip(g: &mut Gfx, i: &str, c: u32, t: &str, s: &str) { g.clear(); g.disc(66., 673., 25., hex(c)); g.icon(i, 66., 673., 30., WHITE); let w = g.text(t, 106., 682., 25., 700, WHITE, A::L, 210.); g.text(s, 106. + w / g.k + 16., 682., 24., 500, WHITE.a(0.78), A::L, 580. - w / g.k); }
pub fn label(n: &str) -> &str { if n == "SMS" { "Messages" } else { n } }
