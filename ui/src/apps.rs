//! The inside of the apps. Every app has its own colours, its own light and its own way to be laid out.
use crate::{gfx::*, icons::*, pages::{Hit, Look, TOP, bar, grip}}; use serde_json::Value as J; use tiny_skia::*;
#[derive(Default, Clone)] pub struct Loc { pub who: String, pub sel: String, pub pw: String, pub shift: u8, pub sym: bool, pub show: bool, pub beat: f32, pub cn: bool, pub nine: bool, pub pre: String, pub cand: Vec<String>, pub next: Vec<String>, pub more: usize, pub send: &'static str }
pub struct Drawn { pub body: Pixmap, pub hits: Vec<Hit>, pub head: Pixmap, pub hh: Vec<Hit>, pub full: bool }
fn s<'a>(j: &'a J, k: &str) -> &'a str { j[k].as_str().unwrap_or("") } fn n(j: &J, k: &str) -> f32 { j[k].as_f64().unwrap_or(0.) as f32 } fn b(j: &J, k: &str) -> bool { j[k].as_bool().unwrap_or(false) }
pub const BGS: [&str; 22] = ["call", "calling", "sms", "music", "ear", "wifi", "sound", "ring", "guard", "guardon", "answer", "power", "qr", "data", "voice", "s-wechat", "wxin", "wxw", "s-tv", "s-yt", "s-agy", "s-cam"];
/// which background belongs to what is shown
pub fn bg_key(w: &J) -> &'static str {
    match s(w, "n") { "phone" => { let c = &w["call"]; if c.is_object() { return if s(c, "state") == "incoming" { "calling" } else { "call" } } match s(w, "view") { "sms" | "write" | "to" | "read" => "sms", _ => "call" } } "music" => if b(w, "bt") { "ear" } else { "music" }, "wifi" => "wifi", "sound" => "sound", "ring" => "ring", "guard" => if b(w, "on") { "guardon" } else { "guard" }, "answer" => "answer", "power" => "power", "qr" => "qr", "details" => "data", "voice" => "voice", "wx" => if s(w, "view") == "write" { "wxw" } else { "wxin" }, "splash" => match s(w, "app") { "WeChat" => "s-wechat", "TV" => "s-tv", "YouTube" => "s-yt", "Camera" => "s-cam", _ => "s-agy" }, _ => "power" }
}
pub fn bg(g: &mut Gfx, key: &str) {
    let k = (g.k, g.ox, g.oy); (g.k, g.ox, g.oy) = (1., 0., 0.); let r = PathBuilder::from_rect(Rect::from_xywh(0., 0., W as f32, H as f32).unwrap());
    let (a, b, v): (u32, u32, &[(f32, f32, f32, u32, f32)]) = match key { "calling" => (0x06140d, 0, &[(374., 250., 420., 0x1f9d5c, 0.45)]), _ => (0, 0, &[]) };
    g.grad(&r, (0., 0.), (420., 720.), hex(a), hex(b)); for q in v { g.glow(q.0, q.1, q.2, hex(q.3).a(q.4)) } (g.k, g.ox, g.oy) = k;
}
/// the keyboard alone, for a program of its own
pub fn keyboard(g: &mut Gfx, loc: &Loc, press: &str, y: f32, h: f32) -> Vec<Hit> { let l = Look { d: &J::Null, press, p: 1., vol: 0., bri: 0., loc }; let mut p = P { g, l: &l, v: vec![], ink: hex(0x15203a) }; p.words(y, h); p.v }
struct P<'a, 'b> { g: &'a mut Gfx, l: &'a Look<'b>, v: Vec<Hit>, ink: C }
impl P<'_, '_> {
    fn hit(&mut self, x: f32, y: f32, w: f32, h: f32, id: &str) { self.v.push(Hit { x, y, w, h, id: id.into() }) }
    fn t(&mut self, s: &str, x: f32, y: f32, z: f32, wt: u16, a: f32, al: A, m: f32) { let c = self.ink.a(a); self.g.text(s, x, y, z, wt, c, al, m); }
    /// round button with a sign, and its name below
    fn round(&mut self, i: &str, x: f32, y: f32, r: f32, bg: C, fg: C, name: &str, id: &str) { let q = r * (1. - 0.08 * self.l.at(id)); self.g.disc(x, y, q, bg); if self.l.at(id) > 0. { self.g.disc(x, y, q, C(0, 0, 0, 0.18 * self.l.at(id))) } self.g.icon(i, x, y, q * 0.92, fg); if !name.is_empty() { self.t(name, x, y + r + 32., 24., 500, 0.85, A::M, 210.) } self.hit(x - r - 14., y - r - 10., 2. * r + 28., 2. * r + if name.is_empty() { 20. } else { 50. }, id) }
    fn pill(&mut self, t: &str, x: f32, y: f32, w: f32, h: f32, bg: C, fg: C, z: f32, id: &str) { let q = self.l.at(id); self.g.rr(x + 3. * q, y + 2. * q, w - 6. * q, h - 4. * q, h / 2., bg); if q > 0. { self.g.rr(x + 3. * q, y + 2. * q, w - 6. * q, h - 4. * q, h / 2., C(0, 0, 0, 0.15 * q)) } self.g.text(t, x + w / 2., y + h / 2. + z * 0.36, z, 650, fg, A::M, w - 20.); self.hit(x, y, w, h, id) }
    fn switch(&mut self, x: f32, y: f32, on: bool, c: C, id: &str) { self.g.rr(x, y, 108., 60., 30., if on { c } else { self.ink.a(0.20) }); self.g.disc(if on { x + 78. } else { x + 30. }, y + 30., 23., if on { hex(NIGHT) } else { WHITE.a(0.85) }); if !id.is_empty() { self.hit(x - 14., y - 14., 136., 88., id) } }
    fn banner(&mut self, t: &str) { if t.is_empty() { return } let (_, h) = self.g.para(t, 0., 0., 560., 27., 600, None, 4, A::M); self.g.rr(64., 214., 620., h + 48., 34., hex(0xffc247)); self.g.para(t, 94., 238., 560., 27., 600, Some(hex(0x2a1b00)), 4, A::M); }
    /// listening to a voice: a light that follows it, the words, and two buttons
    fn hear(&mut self, w: &J, a: u32, c: u32, hint: &str) { let v = &w["vs"]; let st = s(v, "s"); let lv = n(v, "level").min(1.); let go = st == "load" || st == "listening"; self.g.glow(374., 230., 150. + 70. * lv, hex(a).a(0.8)); self.g.disc(374., 230., 62. + 22. * lv, hex(c)); self.g.icon(MIC, 374., 230., 66., hex(NIGHT));
        self.t(match st { "load" => "Getting ready…", "listening" => "Listening…", "none" => "I heard nothing", _ => "Something went wrong" }, 374., 108., 28., 600, 0.8, A::M, 500.); let t = s(v, "text"); let ink = self.ink; self.g.para(if t.is_empty() { if go { hint } else { "Tap Try again and speak" } } else { t }, 60., 370., 628., 36., 600, Some(ink.a(if t.is_empty() { 0.55 } else { 1. })), 4, A::M);
        let q = self.ink.a(0.14); self.pill("Cancel", 40., 576., 326., 82., q, ink, 30., "tap|M6"); self.pill(if go { "Done" } else { "Try again" }, 382., 576., 326., 82., hex(c), hex(NIGHT), 30., "tap|M7"); }
    /// letters. They count when the finger comes down
    fn keys(&mut self, y0: f32, h: f32, dark: bool, enter: &str) { let l = self.l.loc; let r: [&str; 4] = if l.sym { ["1234567890", "@#$%&-+()/", "*\"':;!?=_", "~<>[]{}"] } else { ["1234567890", "qwertyuiop", "asdfghjkl", "zxcvbnm"] }; let (kc, fc) = if dark { (WHITE.a(0.16), WHITE) } else { (WHITE, hex(0x15203a)) }; let u = 71.6;
        let one = |p: &mut Self, t: &str, ic: &str, x: f32, y: f32, w: f32, id: &str, c: C, f: C| { let q = p.l.at(id); p.g.rr(x + 3., y + 3., w - 6., h - 6., 16., c); if q > 0. { p.g.rr(x + 3., y + 3., w - 6., h - 6., 16., hex(SUNNY).a(0.6 * q)) } if ic.is_empty() { p.g.text(t, x + w / 2., y + h / 2. + 11., if t.chars().count() > 1 { 25. } else { 32. }, 550, f, A::M, w) ; } else { p.g.icon(ic, x + w / 2., y + h / 2., 34., f) } p.hit(x + 1., y + 1., w - 2., h - 2., id) };
        for (i, q) in r.iter().enumerate() { let x = 16. + (10 - q.len()) as f32 * u / 2.; for (k, c) in q.chars().enumerate() { let c = if l.shift > 0 { c.to_ascii_uppercase() } else { c }; one(self, &c.to_string(), "", x + k as f32 * u, y0 + i as f32 * h, u, &format!("key|{c}"), kc, fc) } }
        let y = y0 + 3. * h; if !l.sym { one(self, "", UPKEY, 16., y, 104., "key|shift", if l.shift > 0 { hex(SUNNY) } else { kc.a(0.09) }, if l.shift > 0 { hex(NIGHT) } else { fc }); } one(self, "", DEL, 628., y, 104., "key|back", kc.a(0.09), fc); let y = y0 + 4. * h; one(self, if l.sym { "abc" } else { "#+=" }, "", 16., y, 120., "key|sym", kc.a(0.09), fc); one(self, "space", "", 136., y, 380., "key|space", kc, fc.a(0.7)); one(self, enter, "", 516., y, 216., "key|enter", hex(SUNNY), hex(NIGHT)); }
    /// the keyboard for messages: Chinese by pinyin (26 or 9 keys) with suggestions, English, signs
    fn words(&mut self, y0: f32, hh: f32) {
        let l = self.l.loc; let bar = 70.; let h = (hh - bar) / 4.; let ink = WHITE; let blue = hex(SUNNY); let soft = WHITE.a(0.09); let cap = WHITE.a(0.19); let word = hex(SUNNY); let go = hex(NIGHT); let u = 71.6;
        let one = |p: &mut Self, t: &str, ic: &str, x: f32, y: f32, w: f32, h: f32, id: &str, c: C, f: C, z: f32| { let q = p.l.at(id); p.g.rr(x + 3., y + 3., w - 6., h - 6., 16., c); if q > 0. { p.g.rr(x + 3., y + 3., w - 6., h - 6., 16., hex(EMBER).a(0.5 * q)) } if ic.is_empty() { p.g.text(t, x + w / 2., y + h / 2. + z * 0.36, z, 550, f, A::M, w) ; } else { p.g.icon(ic, x + w / 2., y + h / 2., 34., f) } p.hit(x + 1., y + 1., w - 2., h - 2., id) };
        let typing = !l.pre.is_empty(); let w_ = |p: &mut Self, t: &str| (p.g.para(t, 0., 0., 900., 32., 500, None, 1, A::L).0 + 36.).max(62.);
        if typing && l.more > 0 { // all suggestions, page by page
            let mut pages: Vec<Vec<(usize, f32, f32, f32)>> = vec![vec![]]; let (mut x, mut y) = (16., 0.); let r = (hh - h) / 4.; for (i, t) in l.cand.iter().enumerate() { let w = w_(self, t).min(716.); if x + w > 734. { x = 16.; y += r; if y > hh - h - r + 1. { y = 0.; pages.push(vec![]) } } pages.last_mut().unwrap().push((i, x, y, w)); x += w; }
            let n = l.more.min(pages.len()); for (i, x, y, w) in &pages[n - 1] { one(self, &l.cand[*i], "", *x, y0 + y, *w, r, &format!("key|@c{i}"), cap, ink, 32.) } let y = y0 + hh - h; one(self, "", BACK, 16., y, 238., h, "key|less", soft, ink, 28.); if n < pages.len() { one(self, "", GO, 494., y, 238., h, "key|more", soft, ink, 28.) } return }
        // the bar: what is typed and what it can mean, or words that may follow
        if typing { self.g.text(&l.pre, 24., y0 + 20., 23., 500, blue, A::L, 690.); let mut x = 12.; let mut all = true; for (i, t) in l.cand.iter().enumerate() { let w = w_(self, t); if x + w > if i + 1 == l.cand.len() { 736. } else { 672. } { all = false; break } let id = format!("key|@c{i}"); if i == 0 || self.l.at(&id) > 0. { self.g.rr(x + 2., y0 + 26., w - 4., 42., 14., blue.a(if self.l.at(&id) > 0. { 0.35 } else { 0.13 })) } self.g.text(t, x + w / 2., y0 + 59., 32., 550, if i == 0 { word } else { ink }, A::M, w); self.hit(x, y0 + 8., w, bar - 8., &id); x += w; } if !all { self.g.turned("F M 9 5 L 17 12 L 9 19 Z", 704., y0 + 47., 32., ink.a(0.5), 90.); self.hit(674., y0 + 8., 66., bar - 8., "key|more") } }
        else { let mut x = 12.; let end = if l.cn && !l.sym { 640. } else { 736. }; for (i, t) in l.next.iter().enumerate() { let w = w_(self, t); if x + w > end - 280. { break } let id = format!("key|@n{i}"); if self.l.at(&id) > 0. { self.g.rr(x + 2., y0 + 14., w - 4., 48., 14., blue.a(0.3)) } self.g.text(t, x + w / 2., y0 + 49., 32., 500, ink, A::M, w); self.hit(x, y0 + 4., w, bar - 8., &id); x += w; }
            for t in (if l.cn { "，。？！" } else { ",.?!" }).chars() { let id = format!("key|@t{t}"); if self.l.at(&id) > 0. { self.g.rr(x + 2., y0 + 14., 66., 48., 14., blue.a(0.3)) } self.g.text(&t.to_string(), x + 35., y0 + 48., 32., 600, ink.a(0.75), A::M, 60.); self.hit(x, y0 + 4., 70., bar - 8., &id); x += 70.; } if l.cn && !l.sym { let id = "key|nine"; self.g.rr(646., y0 + 14., 86., 48., 24., blue.a(0.13 + 0.3 * self.l.at(id))); self.g.text(if l.nine { "全键" } else { "九键" }, 689., y0 + 47., 25., 600, word, A::M, 80.); self.hit(642., y0 + 4., 96., bar - 6., id) } }
        let y = y0 + bar;
        if l.cn && l.nine && !l.sym { for (i, (t, k)) in [("分词", "cut"), ("ABC", "@9abc"), ("DEF", "@9def"), ("GHI", "@9ghi"), ("JKL", "@9jkl"), ("MNO", "@9mno"), ("PQRS", "@9pqrs"), ("TUV", "@9tuv"), ("WXYZ", "@9wxyz")].iter().enumerate() { one(self, t, "", 16. + (i % 3) as f32 * 196., y + (i / 3) as f32 * h, 196., h, &format!("key|{k}"), if i == 0 { soft } else { cap }, ink, if i == 0 { 27. } else { 31. }) } one(self, "", DEL, 604., y, 128., h, "key|back", soft, ink, 28.); one(self, "，", "", 604., y + h, 128., h, "key|@t，", soft, ink, 34.); one(self, "。", "", 604., y + 2. * h, 128., h, "key|@t。", soft, ink, 34.) }
        else { let r: [&str; 3] = if l.sym { ["1234567890", if l.cn { "：；（）“”、…～@" } else { "@#$%&-+()/" }, if l.cn { "+-*/=%￥#&" } else { "*\"':;_=<>" }] } else { ["qwertyuiop", "asdfghjkl", "zxcvbnm"] }; let up = l.shift > 0 && !l.cn && !l.sym;
            for (i, q) in r.iter().enumerate() { let n = q.chars().count(); let x = if l.sym && i == 2 { 16. } else { 16. + (10 - n) as f32 * u / 2. }; for (k, c) in q.chars().enumerate() { let c = if up { c.to_ascii_uppercase() } else { c }; let id = if l.sym { format!("key|@t{c}") } else { format!("key|{c}") }; one(self, &c.to_string(), "", x + k as f32 * if l.sym && i == 2 { 67. } else { u }, y + i as f32 * h, if l.sym && i == 2 { 67. } else { u }, h, &id, cap, ink, 33.) } }
            if !l.sym { if l.cn { one(self, "分词", "", 16., y + 2. * h, 104., h, "key|cut", soft, ink, 25.) } else { one(self, "", UPKEY, 16., y + 2. * h, 104., h, "key|shift", if up { blue } else { soft }, if up { go } else { ink }, 28.) } } one(self, "", DEL, 628., y + 2. * h, 104., h, "key|back", soft, ink, 28.) }
        let y = y + 3. * h; one(self, if l.sym { if l.cn { "拼" } else { "abc" } } else { "123" }, "", 16., y, 104., h, "key|sym", soft, ink, 26.); one(self, if l.cn { "中/En" } else { "En/中" }, "", 120., y, 122., h, "key|lang", soft, ink, 26.); one(self, if typing { "选定" } else { "space" }, "", 242., y, 290., h, "key|space", cap, ink.a(0.6), 26.); if typing { one(self, "As typed", "", 532., y, 200., h, "key|raw", soft, ink, 27.) } else { one(self, if l.send.is_empty() { "Send" } else { l.send }, "", 532., y, 200., h, "key|enter", blue, go, 29.) }
    }
}
fn hue(t: &str) -> u32 { [0x4a7dff, 0xe2568c, 0x19a974, 0xf08a24, 0x8a5cf0, 0x16a3b8][t.chars().fold(0usize, |a, c| a.wrapping_mul(31).wrapping_add(c as usize)) % 6] }
fn face(p: &mut P, t: &str, x: f32, y: f32, r: f32) { p.g.disc(x, y, r, hex(hue(t))); let c = t.chars().find(|c| c.is_alphabetic()); if let Some(c) = c { p.g.text(&c.to_uppercase().to_string(), x, y + r * 0.38, r * 1.05, 650, WHITE, A::M, 2. * r); } else { p.g.icon("F O 12 8 4.4 M 3.6 20.6 C 3.6 15.8 7.2 13.8 12 13.8 C 16.8 13.8 20.4 15.8 20.4 20.6 Z", x, y, r * 1.15, WHITE) } }
pub fn page(g: &mut Gfx, l: &Look) -> Drawn {
    let w = &l.d["win"]; let k = bg_key(w); let ink = WHITE; let tall = tall(g, l, w, k); let old = g.blank(W, tall); let mut p = P { g, l, v: vec![], ink }; let mut full = true;
    match s(w, "n") {
        "phone" => if w["call"].is_object() { call(&mut p, w) } else { match s(w, "view") { "sms" | "read" => { full = false; if l.loc.who.is_empty() { talks(&mut p, w) } else { talk(&mut p, w) } } "write" => write(&mut p, w), "to" => dial(&mut p, w, false), "wxask" => wxask(&mut p, w), _ => dial(&mut p, w, true) } },
        "music" => if b(w, "bt") { full = false; ear(&mut p, w) } else if !s(&w["vs"], "s").is_empty() { p.hear(w, SUNNY, SUNNY, if matches!(s(w, "tab"), "pod" | "eps") { "说出想搜的播客名字" } else { "Say a song, radio or singer" }) } else { if matches!(s(w, "tab"), "local" | "radio" | "pod" | "eps") { full = false; } music(&mut p, w) },
        "wifi" => if s(w, "kb").is_empty() { full = false; wifi(&mut p, w) } else { join(&mut p, w) }, "sound" => sound(&mut p, w), "ring" => { full = false; ring(&mut p, w) } "guard" => guard(&mut p, w), "answer" => answer(&mut p, w), "power" => power(&mut p, w), "qr" => qr(&mut p, w), "details" => { full = false; data(&mut p, w) } "voice" => voice(&mut p, w), "wx" => match s(w, "view") { "write" => write(&mut p, w), "fast" => fast(&mut p, w), _ => wxin(&mut p, w) }, "splash" => { let (i, _, _) = crate::pages::app_look(s(w, "app")); p.g.icon(i, 374., 300., 190., WHITE); let t = s(w, "app").to_string(); p.t(&t, 374., 470., 40., 700, 0.95, A::M, 500.) } _ => {}
    }
    let hits = std::mem::take(&mut p.v); let body = p.g.blank(W, H); let mut p = P { g: p.g, l, v: vec![], ink }; header(&mut p, w); let hh = std::mem::take(&mut p.v); let head = std::mem::replace(&mut p.g.p, old); Drawn { body, hits, head, hh, full }
}
/// the app that a window belongs to; empty: it leaves no card
pub fn app_name(w: &J) -> &'static str { match s(w, "n") { "phone" if w["call"].is_object() => "", "phone" => if matches!(s(w, "view"), "sms" | "read" | "write" | "to") { "SMS" } else { "Call" }, "music" => if b(w, "bt") { "Earphones" } else { "Music" }, "wifi" => "Wi-Fi", "sound" => "Sound", "ring" => "Ringtone", "guard" => "Guard", "answer" => "Answering", "voice" => "Assistant", "wx" => "WeChat", _ => "" } }
/// where the scrolled part begins
pub fn top_of(w: &J) -> f32 { if s(w, "n") == "wifi" && s(w, "kb").is_empty() || bg_key(w) == "ear" { 128. } else if s(w, "n") == "music" && !b(w, "bt") && s(&w["vs"], "s").is_empty() && s(w, "tab") != "search" { 142. } else { TOP } }
/// the messages have a bar at the bottom, too
pub fn foot(w: &J) -> bool { s(w, "n") == "phone" && !w["call"].is_object() && matches!(s(w, "view"), "sms" | "read") }
/// the name is in the top line; a tap on it goes back
fn header(p: &mut P, w: &J) {
    let t: String = match s(w, "n") { "phone" if w["call"].is_object() => String::new(), "phone" => match s(w, "view") { "sms" | "read" if p.l.loc.who.is_empty() => "Messages".into(), "sms" | "read" => w["sms"].as_array().into_iter().flatten().find(|m| s(m, "id_who") == p.l.loc.who).map(|m| s(m, "who").to_string()).unwrap_or_default(), "write" => "New message".into(), "to" => "Send to".into(), "wxask" => "WeChat".into(), _ => "Call".into() }, "splash" => return, "music" => if b(w, "bt") { "Earphones".into() } else if s(w, "tab") == "search" { match s(w, "skind") { "pod" => "搜索播客".into(), "local" => "筛选已缓存".into(), _ => "搜索音乐".into() } } else { "Music".into() }, "wifi" => if s(w, "kb").is_empty() { "Wi-Fi".into() } else { "Join".into() }, "sound" => "Sound".into(), "ring" => "Ringtone".into(), "guard" => "Guard".into(), "answer" => "Answering".into(), "qr" => "Join my hotspot".into(), "details" => "Data".into(), "power" => if s(w, "go").is_empty() { "Power".into() } else { return }, "voice" => "Assistant".into(), "wx" => match s(w, "view") { "write" => s(w, "title").into(), "fast" => "Quick words".into(), _ => "WeChat".into() }, _ => String::new() };
    bar(p.g, p.l, &t, p.ink); if !t.is_empty() { p.hit(0., 0., 300., 76., "back") }
    // Pinned 4-tab Music top switcher (`播放 | 已缓存 | 电台 | 播客`), hidden during BT/voice/keyboard overlays.
    if s(w, "n") == "music" && !b(w, "bt") && s(&w["vs"], "s").is_empty() && s(w, "tab") != "search" {
        let tab = s(w, "tab"); let cur = if tab == "local" { 1 } else if tab == "radio" { 2 } else if matches!(tab, "pod" | "eps") { 3 } else { 0 };
        p.g.rr(24., 74., 700., 58., 29., hex(PLATE));
        for (i, label) in ["播放", "已缓存", "电台", "播客"].iter().enumerate() {
            let x = 28. + i as f32 * 173.; let on = i == cur; let id = format!("pick|mtab|{i}");
            if on { p.g.rr(x, 78., 172., 50., 25., hex(SUNNY)); } else if p.l.at(&id) > 0. { p.g.rr(x, 78., 172., 50., 25., WHITE.a(0.12)); }
            p.g.text(label, x + 86., 113., 25., if on { 700 } else { 550 }, if on { hex(NIGHT) } else { WHITE.a(0.78) }, A::M, 160.);
            p.hit(x, 72., 172., 62., &id);
        }
    }
    // Bottom action bar for Messages with a 24 px top alpha-fade so scrolled cards/bubbles never clip abruptly.
    let gi = WHITE.a(0.4); if foot(w) {
        let k = (p.g.k, p.g.ox, p.g.oy); let yf = 576. * k.0 + k.2; let ys = 602. * k.0 + k.2; (p.g.k, p.g.ox, p.g.oy) = (1., 0., 0.);
        if let Some(rf) = Rect::from_xywh(-20., yf, 788., (ys - yf).max(2.)) { p.g.grad(&PathBuilder::from_rect(rf), (0., yf), (0., ys), C(0, 0, 0, 0.), hex(0)); }
        p.g.rr(-60., ys, 868., 220., 1., hex(0)); (p.g.k, p.g.ox, p.g.oy) = k;
        if p.l.loc.who.is_empty() { p.pill("New message", 174., 610., 400., 66., hex(SUNNY), hex(NIGHT), 29., "tap|Q3") } else { let id = format!("reply|{}", p.l.loc.who); p.pill("Reply", 174., 610., 400., 66., hex(SUNNY), hex(NIGHT), 29., &id) }
        p.hit(0., 600., 748., 6., "")
    } if s(w, "n") != "power" { grip(p.g, gi) }
    if s(w, "n") == "wifi" && s(w, "kb").is_empty() { p.switch(606., 66., b(w, "on"), hex(SUNNY), "tap|WT") }
    if bg_key(w) == "ear" { let t = if !b(w, "bton") { "off" } else if b(w, "scan") { "searching…" } else { "" }; p.t(t, 712., 108., 25., 500, 0.75, A::R, 240.) }
}
const EMBER: u32 = SUNNY; const PLUS: u32 = 0x2c2c2e;
fn tall(g: &mut Gfx, l: &Look, w: &J, k: &str) -> u32 {
    let c = |q: &str| w[q].as_array().map_or(0, |a| a.len()) as f32; let y = match s(w, "n") {
        "phone" if k == "sms" && matches!(s(w, "view"), "sms" | "read") => if l.loc.who.is_empty() { TOP + 8. + groups(w).len() as f32 * 138. + 130. } else { thread(g, l, w).1 + 130. },
        "music" if k == "ear" => 326. + c("devs") * 112.,
        "music" if s(w, "tab") == "local" => 232. + c("litems") * 102. + if n(w, "lpages") > 1. { 114. } else { 40. },
        "music" if s(w, "tab") == "radio" => 152. + c("radios") * 108. + 40.,
        "music" if s(w, "tab") == "pod" => { let rn = c("pod_res"); let extra = if rn > 0. { 54. + rn * 108. + 44. } else if b(w, "pod_busy") || !s(w, "pod_q").is_empty() { 54. } else { 0. }; 236. + extra + c("pods") * 108. + 40. },
        "music" if s(w, "tab") == "eps" => 232. + c("eps") * 124. + 40.,
        "wifi" if s(w, "kb").is_empty() => 350. + c("nets") * 88. + 20., "ring" => TOP + c("list") * 104. + 20., "details" => 330. + c("rows") * 74. + 20., _ => 0. };
    (y * g.k + g.oy).max(H as f32) as u32
}
// ---- calls: green, large, nothing but the number
fn key12(p: &mut P, i: usize, light: bool) { let d = &"123456789*0#"[i..i + 1]; let t = ["", "ABC", "DEF", "GHI", "JKL", "MNO", "PQRS", "TUV", "WXYZ", "", "+", ""][i]; let (x, y) = (34. + (i % 3) as f32 * 170., 154. + (i / 3) as f32 * 130.); let id = format!("pick|kp|{i}"); let q = p.l.at(&id); plate(p, x, y, 160., 120., light, q); p.t(d, x + 80., if t.is_empty() { y + 78. } else { y + 63. }, 48., 600, 1., A::M, 100.); p.t(t, x + 80., y + 97., 21., 600, 0.5, A::M, 120.); p.hit(x - 5., y - 5., 170., 130., &id) }
fn plate(p: &mut P, x: f32, y: f32, w: f32, h: f32, light: bool, q: f32) { let _ = light; p.g.rr(x, y, w, h, 44., hex(PLATE)); if q > 0. { p.g.rr(x, y, w, h, 44., WHITE.a(0.20 * q)) } }
fn dial(p: &mut P, w: &J, call: bool) {
    let num = s(w, "nice"); let light = !call; if num.is_empty() { let q = s(w, "last"); p.t(if call && !q.is_empty() { "tap here to redial" } else if call { "Enter a number" } else { "To which number?" }, 374., 122., 30., 500, 0.5, A::M, 600.) } else { p.t(num, 374., 128., if num.len() < 15 { 56. } else { 38. }, 500, 1., A::M, 660.) } p.hit(60., 78., 628., 72., "tap|NB");
    for i in 0..12 { key12(p, i, light) } let ok = num.chars().filter(|c| c.is_ascii_digit()).count() >= 3; let q = p.l.at("tap|DIAL"); p.g.rr(554., 154., 160., 250., 60., if ok { hex(if call { 0x30d26f } else { SUNNY }) } else { hex(PLATE) }); if q > 0. { p.g.rr(554., 154., 160., 250., 60., C(0, 0, 0, 0.2 * q)) } p.g.icon(if call { CALL } else { TICK }, 634., 279., 88., if ok { hex(NIGHT) } else { WHITE.a(0.35) }); p.hit(549., 149., 170., 260., "tap|DIAL");
    let q = p.l.at("tap|DL"); plate(p, 554., 414., 160., 120., light, q); let i = p.ink; p.g.icon(DEL, 634., 474., 50., i.a(if num.is_empty() { 0.3 } else { 0.85 })); if !num.is_empty() { p.hit(549., 409., 170., 130., "tap|DL") }
    if call { let q = p.l.at("app|SMS"); plate(p, 554., 544., 160., 120., light, q); p.g.icon(CHAT, 634., 604., 50., i.a(0.85)); p.hit(549., 539., 170., 130., "app|SMS") } p.banner(s(w, "note"));
}
fn call(p: &mut P, w: &J) {
    let c = &w["call"]; let st = s(c, "state"); let who = s(c, "who"); let red = hex(0xf0405a); let green = hex(0x27d071); let soft = WHITE.a(0.16);
    if b(w, "keys") && st == "active" { p.t(if s(w, "num").is_empty() { who } else { s(w, "num") }, 374., 116., 46., 600, 1., A::M, 600.); for i in 0..12 { let d = &"123456789*0#"[i..i + 1]; let x = 154. + (i % 3) as f32 * 220.; let y = 200. + (i / 3) as f32 * 98.; let id = format!("pick|kp|{i}"); p.g.rr(x - 98., y - 43., 196., 86., 43., WHITE.a(0.12 + 0.25 * p.l.at(&id))); p.t(d, x, y + 16., 46., 500, 1., A::M, 80.); p.hit(x - 108., y - 48., 216., 96., &id) } p.pill("Back", 56., 566., 196., 78., soft, WHITE, 30., "tap|Q1"); p.g.disc(374., 604., 50., red); p.g.turned(CALL, 374., 604., 50., WHITE, 135.); p.hit(310., 546., 128., 116., "tap|HU"); return }
    if b(c, "helper") && st == "active" { p.g.icon(SPARK, 60., 96., 48., hex(0xa9c4ff)); p.t(who, 98., 106., 34., 650, 1., A::L, 440.); p.t(s(c, "dur"), 704., 104., 30., 500, 0.75, A::R, 140.); let t: Vec<&str> = c["words"].as_array().into_iter().flatten().filter_map(|q| q.as_str()).collect(); let mut y = 540.; if t.is_empty() { p.g.para("The assistant is talking. What the caller says appears here.", 60., 260., 628., 32., 500, Some(WHITE.a(0.6)), 4, A::M); } for q in t.iter().rev() { let (tw, h) = p.g.para(q, 0., 0., 560., 29., 500, None, 5, A::L); y -= h + 40.; if y < 134. { break } p.g.rr(36., y, tw + 52., h + 28., 30., WHITE.a(0.16)); p.g.para(q, 62., y + 14., 562., 29., 500, Some(WHITE), 5, A::L); } p.pill("Hang up", 40., 568., 326., 82., red, WHITE, 30., "tap|CL2"); p.pill("Take over", 382., 568., 326., 82., green, hex(0x04240f), 30., "tap|CR2"); return }
    for (r, a) in [(116., 0.06), (98., 0.10)] { p.g.disc(374., 208., r, WHITE.a(a)) } face(p, who, 374., 208., 80.); p.t(who, 374., 366., if who.chars().count() < 14 { 52. } else { 38. }, 650, 1., A::M, 660.);
    p.t(&match st { "incoming" => s(c, "kind").to_string(), "joining" => "Connecting…".into(), "dialing" => "Calling…".into(), "ringing" => "It rings…".into(), "active" => s(c, "dur").into(), "ended" => { let q = s(c, "why"); if q.is_empty() { "Call ended".into() } else { q.into() } } q => q.into() }, 374., 412., 29., 500, 0.8, A::M, 660.);
    let wx = b(c, "wx"); let hang = |p: &mut P, x: f32, n: &str, id: &str| { let r = 54. * (1. - 0.08 * p.l.at(id)); p.g.disc(x, 540., r, red); p.g.turned(CALL, x, 540., 52., WHITE, 135.); p.t(n, x, 628., 24., 500, 0.85, A::M, 200.); p.hit(x - 90., 470., 180., 176., id) };
    if st == "incoming" { if wx && !b(c, "video") { hang(p, 190., "Decline", "tap|CL2"); p.round(CALL, 558., 540., 54., green, WHITE, "Answer", "tap|CR2") } else { hang(p, 130., "Decline", "tap|Q1"); if wx { p.round(CALL, 374., 540., 54., hex(0x3f7bff), WHITE, "No camera", "tap|Q2") } else { p.round(SPARK, 374., 540., 54., hex(SUNNY), hex(NIGHT), "Assistant", "tap|Q2") } p.round(CALL, 618., 540., 54., green, WHITE, "Answer", "tap|Q3") } }
    else if st != "ended" { if st == "active" { let m = b(c, "mute"); p.round(if m { NOMIC } else { MIC }, 100., 540., 50., if m { WHITE } else { soft }, if m { hex(0x10301f) } else { WHITE }, if m { "Muted" } else { "Mute" }, if wx { "tap|CL3" } else { "tap|W3" }); if !wx { p.round(KEYS, 283., 540., 50., soft, WHITE, "Keys", "tap|W4") } let e = b(c, "ear"); p.round(if e { HEAD } else { VOL }, 465., 540., 50., soft, WHITE, if e { "Earphones" } else { "Speaker" }, if wx { "tap|CR3" } else { "tap|W5" }); if b(c, "quiet") { p.t("Microphone off there", 374., 452., 25., 500, 0.7, A::M, 500.) } hang(p, 648., "Hang up", "tap|HU") } else { hang(p, 374., "Hang up", "tap|HU") } }
}
fn wxask(p: &mut P, w: &J) { let who = s(w, "text"); face(p, who, 374., 200., 84.); if b(w, "going") { p.t("Calling…", 374., 380., 44., 650, 1., A::M, 600.); return } p.t(&format!("Call {who}?"), 374., 356., 44., 650, 1., A::M, 660.); p.round(CALL, 200., 500., 62., hex(0x27d071), WHITE, "Voice", "tap|VOICE"); p.round(CAM, 548., 500., 62., hex(0x3f7bff), WHITE, "Video", "tap|VIDEO"); p.banner(s(w, "note")); }
// ---- WeChat: what is not a chat: signing in, quick words. Green
fn wxin(p: &mut P, w: &J) { let m: Vec<&str> = w["m"].as_array().into_iter().flatten().filter_map(|q| q.as_str()).collect(); let st = s(w, "st");
    if !m.is_empty() { let c = m.len() as f32; let q = (400. / c).floor(); let z = q * c; let (x, y) = (374. - z / 2., 112.); p.g.rr(x - 30., y - 30. + 12., z + 60., z + 60., 40., WHITE); let y = y + 12.; let (k, ox, oy) = (p.g.k, p.g.ox, p.g.oy); let u = (q * k).floor(); let (x0, y0) = ((374. * k + ox - u * c / 2.).round(), ((y + z / 2.) * k + oy - u * c / 2.).round()); let mut b = PathBuilder::new(); for (j, r) in m.iter().enumerate() { for (i, t) in r.bytes().enumerate() { if t == b'#' { b.push_rect(Rect::from_xywh(x0 + i as f32 * u, y0 + j as f32 * u, u, u).unwrap()) } } } if let Some(b) = b.finish() { let mut a = Paint::default(); a.set_color_rgba8(8, 40, 22, 255); a.anti_alias = false; p.g.p.fill_path(&b, &a, FillRule::Winding, Transform::identity(), None) } p.t("Scan it with WeChat on your main phone", 374., 602., 28., 650, 1., A::M, 680.); p.t("when it gets too old, ask for a new one", 374., 640., 23., 500, 0.75, A::M, 680.); return }
    let busy = matches!(st, "starting" | "code" | "connect"); p.g.disc(374., 224., 84., WHITE.a(0.14)); p.g.icon(if st == "allow" { TICK } else { SMILE }, 374., 224., 100., WHITE); let t = match st { "starting" => "Starting…", "off" => "WeChat is not running", "code" => "Getting the code…", "connect" => "Connecting…", "allow" => "Now allow it on your main phone", "bad" => s(w, "why"), _ => "Sign in with a code" }; let (_, h) = p.g.para(t, 54., 330., 640., 38., 700, Some(WHITE), 3, A::M);
    if matches!(st, "ask" | "bad") { p.g.para("You scan it with WeChat on your main phone. This is not Tencent's own app: WeChat may restrict accounts that use it.", 64., 342. + h, 620., 26., 500, Some(WHITE.a(0.82)), 4, A::M); p.pill("Show the code", 184., 572., 380., 88., hex(SUNNY), hex(NIGHT), 32., "tap|C2") } else if busy || st == "allow" { p.pill("Cancel", 254., 580., 240., 76., WHITE.a(0.18), WHITE, 29., "tap|C1") } }
fn fast(p: &mut P, w: &J) { for (i, t) in w["list"].as_array().into_iter().flatten().enumerate() { let (x, y) = (20. + (i % 2) as f32 * 359., 92. + (i / 2) as f32 * 96.); let id = format!("pick|fast|{i}"); p.g.rr(x, y, 349., 86., 43., hex(if p.l.at(&id) > 0. { 0x3a3a3c } else { PLATE })); p.g.text(t.as_str().unwrap_or(""), x + 174., y + 54., 29., 600, WHITE, A::M, 320.); p.hit(x, y, 349., 92., &id) } }
// ---- messages: clean OLED cards, 2-line sanitized preview, grouped chat bubbles
fn groups(w: &J) -> Vec<(String, Vec<&J>)> { let mut v: Vec<(String, Vec<&J>)> = vec![]; for m in w["sms"].as_array().into_iter().flatten() { let k = s(m, "id_who"); if let Some(q) = v.iter_mut().find(|q| q.0 == k) { q.1.push(m) } else { v.push((k.into(), vec![m])) } } v }
fn talks(p: &mut P, w: &J) {
    let v = groups(w);
    if v.is_empty() && !b(w, "wait") {
        p.g.disc(374., 282., 72., WHITE.a(0.06));
        p.g.icon(CHAT, 374., 282., 78., WHITE.a(0.32));
        p.t("No messages yet", 374., 402., 32., 600, 0.65, A::M, 500.);
        return;
    }
    let ink = WHITE;
    for (i, (k, m)) in v.iter().enumerate() {
        let y = TOP + 8. + i as f32 * 138.;
        let id = format!("loc|{k}");
        let new = m.iter().any(|q| b(q, "new"));
        let press = p.l.at(&id);
        let card_bg = if new { hex(0x212126) } else { hex(0x141417) };
        p.g.rr(20., y, 708., 128., 28., card_bg);
        if press > 0. { p.g.rr(20., y, 708., 128., 28., hex(EMBER).a(0.18 * press)); }
        let who = s(m[0], "who");
        face(p, who, 68., y + 64., 31.);
        if new {
            p.g.disc(91., y + 40., 10., card_bg);
            p.g.disc(91., y + 40., 7., hex(SUNNY));
        }
        p.g.text(who, 114., y + 45., 31., 700, ink, A::L, 385.);
        let (st_t, st_c) = if b(m[0], "bad") { ("Not sent", hex(0xff6a75)) } else if b(m[0], "busy") { ("Sending…", hex(SUNNY)) } else { (s(m[0], "at"), if new { hex(SUNNY) } else { ink.a(0.52) }) };
        p.g.text(st_t, 684., y + 42., 22., if new { 650 } else { 500 }, st_c, A::R, 170.);
        p.g.icon(GO, 702., y + 34., 22., ink.a(0.32));
        let clean = s(m[0], "text").split_whitespace().collect::<Vec<_>>().join(" ");
        let preview = if b(m[0], "out") { format!("You: {clean}") } else { clean };
        p.g.para(&preview, 114., y + 54., 578., 24., 450, Some(ink.a(if new { 0.90 } else { 0.62 })), 2, A::L);
        p.hit(20., y, 708., 128., &id);
    }
}
const BUBBLE_W: f32 = 540.;
fn thread(g: &mut Gfx, l: &Look, w: &J) -> (Vec<(f32, f32, f32, J)>, f32) {
    let mut v = vec![];
    let mut y = TOP + 12.;
    let mut m: Vec<&J> = w["sms"].as_array().into_iter().flatten().filter(|m| s(m, "id_who") == l.loc.who).collect();
    m.reverse();
    for q in m {
        let (tw, h) = g.para(s(q, "text"), 0., 0., BUBBLE_W, 28., 450, None, 0, A::L);
        v.push((y, tw, h, q.clone()));
        let bh = h + 28.;
        y += bh + 48. + if l.loc.sel == s(q, "id") { 68. } else { 0. };
    }
    (v, y)
}
fn talk(p: &mut P, w: &J) {
    let (v, _) = thread(p.g, p.l, w);
    for (y, tw, h, m) in v {
        let out = b(&m, "out");
        let txt = s(&m, "text");
        let sel = p.l.loc.sel == s(&m, "id");
        let bw = tw.min(BUBBLE_W).max(88.) + 48.;
        let bh = h + 28.;
        let x = if out { 726. - bw } else { 22. };
        let id = format!("sel|{}", s(&m, "id"));
        let is_scam = !out && txt.starts_with("Careful, this sounds like a scam:");
        let is_asst = !out && (txt.starts_with("The assistant took the call:") || txt.starts_with("Advertisement"));
        let bg = if out {
            if b(&m, "bad") { hex(0x7a202c) } else { hex(0x2563eb) }
        } else if is_scam {
            hex(0x2d181c)
        } else if is_asst {
            hex(0x1c2230)
        } else {
            hex(0x232327)
        };
        if sel { p.g.rr(x - 2., y - 2., bw + 4., bh + 4., 28., WHITE.a(0.32)); }
        p.g.rr(x, y, bw, bh, 26., bg);
        if is_scam || is_asst {
            p.g.rr(x + 9., y + 14., 4., (bh - 28.).max(18.), 2., hex(if is_scam { 0xff5a65 } else { SUNNY }));
        }
        p.g.para(txt, x + 24., y + 14., BUBBLE_W, 28., 450, Some(WHITE), 0, A::L);
        let t = if b(&m, "bad") { "Not sent" } else if b(&m, "busy") { "Sending…" } else { s(&m, "at") };
        p.g.text(t, if out { 720. } else { 30. }, y + bh + 22., 21., 500, if b(&m, "bad") { hex(0xff6a75) } else { WHITE.a(0.48) }, if out { A::R } else { A::L }, 300.);
        p.hit(x, y, bw, bh, &id);
        if sel {
            p.pill("Delete", if out { 558. } else { 22. }, y + bh + 34., 168., 54., hex(0xe0394f), WHITE, 25., &format!("del|{}", s(&m, "id")));
        }
    }
}
fn write(p: &mut P, w: &J) {
    if !s(&w["vs"], "s").is_empty() { let v = std::mem::take(&mut p.v); p.v = v; p.hear(w, SUNNY, SUNNY, "Say your message"); return } let wx = s(w, "n") == "wx"; let num = s(w, "nice"); let t = &p.l.loc.pw.clone(); if wx { let q = s(w, "quote"); p.g.rr(20., 86., 708., 72., 36., hex(PLATE)); p.g.text(if q.is_empty() { s(w, "to") } else { q }, 46., 132., 28., if q.is_empty() { 650 } else { 450 }, WHITE, A::L, 640.); } else { p.g.rr(20., 86., 708., 72., 36., hex(PLATE)); p.g.text("To", 46., 131., 26., 500, WHITE.a(0.55), A::L, 60.); p.g.text(if num.is_empty() { "tap to enter the number" } else { num }, 92., 132., 29., if num.is_empty() { 400 } else { 650 }, WHITE.a(if num.is_empty() { 0.55 } else { 1. }), A::L, 580.); p.hit(20., 84., 708., 78., "tap|W1"); }
    p.g.rr(19., 167., 570., 140., 37., WHITE.a(0.12)); p.g.rr(20., 168., 568., 138., 36., hex(PLATE)); let (_, h) = p.g.para(if t.is_empty() { " " } else { t }, 0., 0., 516., 28., 450, None, 0, A::L); if t.is_empty() { p.g.para("Type, or tap the microphone and say it", 46., 190., 516., 28., 400, Some(WHITE.a(0.55)), 2, A::L); } else { let n = 112f32 / 37.; let cutl = (h / 37.).ceil() - n.floor(); if cutl <= 0. { p.g.para(t, 46., 184., 516., 28., 450, Some(WHITE), 0, A::L); } else { let q: String = { let c: Vec<char> = t.chars().collect(); let mut a = 0; while a < c.len() && p.g.para(&c[a..].iter().collect::<String>(), 0., 0., 516., 28., 450, None, 0, A::L).1 > 112. { a += 6 } format!("…{}", c[a.min(c.len())..].iter().collect::<String>()) }; p.g.para(&q, 46., 184., 516., 28., 450, Some(WHITE), 3, A::L); } }
    p.round(MIC, 660., 237., 52., hex(SUNNY), hex(NIGHT), "", "tap|W3"); p.words(312., 372.); p.banner(s(w, "note"));
}
// ---- music: warm vinyl player + paginated cached library + direct public radio & podcast RSS + 3-mode keyboard search
fn music(p: &mut P, w: &J) {
    match s(w, "tab") { "search" => music_search(p, w), "local" => music_local(p, w), "radio" => music_radio(p, w), "pod" => music_pod(p, w), "eps" => music_eps(p, w), _ => music_play(p, w) }
}
/// Full Chinese Pinyin (26/9-key) + English keyboard search overlay supporting YouTube songs, local cache filter, and Apple Podcasts.
fn music_search(p: &mut P, w: &J) {
    let sk = s(w, "skind"); let cur = if sk == "local" { 1 } else if sk == "pod" { 2 } else { 0 };
    p.g.rr(20., 84., 708., 58., 29., hex(PLATE));
    for (i, (label, id)) in [("搜歌曲", "tap|MSKS"), ("筛已缓存", "tap|MSKL"), ("搜播客", "tap|MSKP")].iter().enumerate() {
        let x = 24. + i as f32 * 233.; let on = i == cur;
        if on { p.g.rr(x, 88., 232., 50., 25., hex(SUNNY)); }
        p.g.text(label, x + 116., 122., 25., if on { 700 } else { 550 }, if on { hex(NIGHT) } else { WHITE.a(0.75) }, A::M, 220.);
        p.hit(x, 82., 232., 62., id);
    }
    let t = &p.l.loc.pw.clone();
    p.g.rr(19., 159., 570., 136., 35., WHITE.a(0.14)); p.g.rr(20., 160., 568., 134., 34., hex(PLATE));
    if t.is_empty() {
        let ph = match sk { "pod" => "输入播客名称或话题，或点右侧语音", "local" => "输入歌名或歌手筛选本地缓存（留空显示全部）", _ => "输入歌名、歌手或风格，或点右侧语音" };
        p.g.para(ph, 46., 184., 516., 27., 400, Some(WHITE.a(0.55)), 2, A::L);
    } else {
        p.g.para(t, 46., 180., 516., 30., 500, Some(WHITE), 3, A::L);
    }
    p.round(MIC, 660., 227., 52., hex(SUNNY), hex(NIGHT), "", "tap|MSMIC");
    p.words(308., 378.);
}
/// Paginated local cached-songs browser (30 items/page keeps offscreen Pixmap ~9.5 MB even up to 3,000 tracks).
/// Highlights the currently playing track ID (`vid`) in `SUNNY` and supports instant keyword filter + offline shuffle.
fn music_local(p: &mut P, w: &J) {
    let lq = s(w, "lq"); let tot = n(w, "ltotal") as i32; let pg = n(w, "lpage") as i32; let pgs = (n(w, "lpages") as i32).max(1);
    let bw = if !lq.is_empty() { 430. } else { 536. };
    p.g.rr(20., 152., bw, 66., 33., hex(0x242428));
    p.g.icon(KEYS, 58., 185., 26., hex(SUNNY));
    let hint = if !lq.is_empty() { format!("筛选：{lq} ({tot} 首)") } else { format!("筛选本地缓存 · 共 {tot} 首") };
    p.g.text(&hint, 90., 195., 24., 600, WHITE.a(0.9), A::L, bw - 104.);
    p.hit(20., 152., bw, 66., "tap|MKBLOC");
    if !lq.is_empty() { p.pill("清除", 460., 158., 96., 54., WHITE.a(0.14), WHITE, 22., "tap|MLCLR"); }
    p.pill("随机播", 568., 152., 160., 66., hex(SUNNY), hex(NIGHT), 25., "tap|MLSHUF");
    let cur = if s(w, "kind") == "yt" && !matches!(s(w, "st"), "off" | "error") { s(w, "vid") } else { "" };
    let items: Vec<&J> = w["litems"].as_array().into_iter().flatten().collect();
    if items.is_empty() {
        p.t(if lq.is_empty() { "还没有缓存歌曲" } else { "没有匹配的本地歌曲" }, 374., 360., 30., 550, 0.65, A::M, 600.);
        return;
    }
    for (i, r) in items.iter().enumerate() {
        let vid = r[0].as_str().unwrap_or(""); let tt = r[1].as_str().unwrap_or(""); let ar = r[2].as_str().unwrap_or("");
        let y = 232. + i as f32 * 102.; let id = format!("pick|loc|{i}"); let on = !cur.is_empty() && cur == vid;
        p.g.rr(20., y, 708., 92., 32., if on { hex(SUNNY) } else { hex(if p.l.at(&id) > 0. { 0x3a3a3c } else { PLATE }) });
        let fg = if on { hex(NIGHT) } else { WHITE };
        p.g.disc(68., y + 46., 27., if on { hex(NIGHT).a(0.14) } else { hex(hue(if ar.is_empty() { tt } else { ar })).a(0.24) });
        p.g.icon(NOTE, 68., y + 46., 30., if on { hex(NIGHT) } else { hex(hue(if ar.is_empty() { tt } else { ar })) });
        p.g.text(tt, 112., if ar.is_empty() { y + 56. } else { y + 42. }, 28., 650, fg, A::L, 534.);
        if !ar.is_empty() { p.g.text(ar, 112., y + 73., 22., 500, fg.a(0.70), A::L, 534.); }
        p.g.icon(if on { VOL } else { PLAY }, 686., y + 46., 26., fg.a(if on { 0.9 } else { 0.45 }));
        p.hit(20., y, 708., 92., &id);
    }
    if pgs > 1 {
        let py = 232. + items.len() as f32 * 102. + 10.;
        p.pill("← 上一页", 20., py, 210., 64., WHITE.a(if pg > 0 { 0.16 } else { 0.06 }), WHITE.a(if pg > 0 { 1. } else { 0.35 }), 25., "tap|MLPREV");
        p.t(&format!("第 {} / {} 页", pg + 1, pgs), 374., py + 41., 25., 600, 0.72, A::M, 240.);
        p.pill("下一页 →", 518., py, 210., 64., WHITE.a(if pg + 1 < pgs { 0.16 } else { 0.06 }), WHITE.a(if pg + 1 < pgs { 1. } else { 0.35 }), 25., "tap|MLNEXT");
    }
}
/// Main Now Playing screen for YouTube Music, live public Radio (`LIVE` badge), and Podcasts (`-15s` / `+30s` skip).
/// Tapping `已缓存到本地 ›` jumps directly into the `已缓存` tab (`pick|mtab|1`).
fn music_play(p: &mut P, w: &J) {
    let st = s(w, "st"); let kind = s(w, "kind"); let on = !matches!(st, "off" | "error"); let go = matches!(st, "playing" | "starting" | "waiting");
    let (g1, g2, ic) = match kind { "radio" => (0x18c4b8, 0x2563eb, SHARE), "podcast" => (0xf97316, 0xe11d48, MIC), _ => (0xff6a9a, 0x6a3cff, NOTE) };
    p.g.rr(40., 162., 228., 228., 44., C(0, 0, 0, 0.35)); p.g.grad(&squircle(36., 156., 228., 228., 44.), (36., 156.), (264., 384.), hex(g1), hex(g2));
    for r in [90., 74., 58.] { p.g.arc(150., 270., r, 0., 360., 2., WHITE.a(0.22)) } p.g.disc(150., 270., 44., hex(0x141022)); p.g.icon(ic, 150., 270., 46., WHITE);
    if on && kind == "radio" { p.g.rr(102., 342., 96., 32., 16., hex(0xe11d48)); p.g.disc(122., 358., 5., WHITE); p.g.text("LIVE", 158., 366., 20., 700, WHITE, A::M, 64.); }
    let badge = if !on { "" } else if st == "starting" { "连接中…" } else if st == "waiting" { "等待语音助手" } else if st == "paused" { "已暂停" } else if kind == "radio" { "LIVE · 免费电台" } else if kind == "podcast" { "公开播客" } else { "YouTube 音乐" };
    if !badge.is_empty() { p.g.text(badge, 294., 180., 22., 650, if kind == "radio" && st == "playing" { hex(0x38bdf8) } else if kind == "podcast" { hex(0xfb923c) } else { WHITE.a(0.75) }, A::L, 410.); }
    let t = if on { let q = s(w, "title"); if q.is_empty() { s(w, "ask") } else { q } } else if st == "error" { s(w, "note") } else { "YouTube 华语歌单" };
    let tlines = if on && matches!(kind, "radio" | "podcast") { 2 } else { 3 };
    let (_, h) = p.g.para(t, 294., 190., 420., 34., 700, Some(WHITE), tlines, A::L);
    let sub = if on { s(w, "artist").to_string() } else { format!("本地已缓存 {} 首 · 点播放听歌，上方切电台/播客", n(w, "songs") as i32) };
    let slines = if on && matches!(kind, "radio" | "podcast") { 1 } else { 2 };
    p.g.para(&sub, 294., 198. + h, 420., 24., 500, Some(WHITE.a(0.72)), slines, A::L);
    if on && kind == "podcast" {
        p.pill("-15s", 294., 340., 116., 50., WHITE.a(0.15), WHITE, 23., "tap|M15B");
        p.pill("+30s", 420., 340., 116., 50., WHITE.a(0.15), WHITE, 23., "tap|M30F");
        p.pill("YouTube", 546., 340., 164., 50., WHITE.a(0.18), hex(SUNNY), 23., "tap|MYT");
    } else if on && kind == "radio" {
        p.pill("切回 YouTube", 294., 340., 234., 50., WHITE.a(0.18), hex(SUNNY), 23., "tap|MYT");
        p.pill("键盘搜歌", 542., 340., 166., 50., WHITE.a(0.16), WHITE, 23., "tap|MKB");
    } else if on && !s(w, "title").is_empty() {
        match s(w, "save") {
            "local" => { p.g.icon(TICK, 310., 366., 28., hex(0x7dffb0)); p.t("已缓存到本地 ›", 336., 374., 23., 500, 0.85, A::L, 200.); p.hit(290., 336., 242., 58., "pick|mtab|1") }
            "saving" => p.t(&format!("缓存中 {:.0} %", n(w, "pct")), 294., 374., 23., 600, 0.85, A::L, 220.),
            "no" | "failed" => p.pill(if s(w, "save") == "no" { "缓存" } else { "重试" }, 294., 340., 136., 50., WHITE.a(0.18), WHITE, 24., "tap|M8"),
            _ => {}
        }
        p.pill("键盘搜歌", 544., 340., 164., 50., WHITE.a(0.16), WHITE, 23., "tap|MKB");
    } else if on {
        p.pill("键盘搜歌", 294., 340., 164., 50., WHITE.a(0.16), WHITE, 23., "tap|MKB");
    }
    if on && n(w, "len") > 0. {
        let (a, l) = (n(w, "pos"), n(w, "len")); p.g.rr(40., 424., 668., 10., 5., WHITE.a(0.2)); let q = (668. * a / l).clamp(10., 668.); p.g.rr(40., 424., q, 10., 5., hex(SUNNY)); p.g.disc(40. + q, 429., 13., hex(SUNNY));
        let f = |v: f32| { let s = v as i32; if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, (s % 3600) / 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) } };
        p.t(&f(a), 40., 472., 24., 500, 0.7, A::L, 140.); p.t(&f(l), 708., 472., 24., 500, 0.7, A::R, 140.)
    } else if on && kind == "radio" {
        p.g.rr(40., 424., 668., 6., 3., WHITE.a(0.16)); p.g.rr(40., 424., 668., 6., 3., hex(0x38bdf8).a(0.55));
        let f = |v: f32| format!("已收听 {}:{:02}", v as i32 / 60, v as i32 % 60);
        p.t(&f(n(w, "pos")), 40., 470., 23., 500, 0.68, A::L, 260.); p.t("点击下一首切换电台", 708., 470., 23., 500, 0.62, A::R, 300.);
    } else if !on {
        let dl = s(w, "dls"); let saving = dl == "saving";
        let q = if saving { format!("缓存中 {:.0}/{:.0}，点停", n(w, "dlp"), n(w, "dll")) } else if dl == "saved" { "已缓存到本地".into() } else if dl == "error" { "缓存失败".into() } else { "缓存 20 首离线听".to_string() };
        p.pill("键盘搜歌", 40., 416., 236., 64., hex(PLATE), hex(SUNNY), 25., "tap|MKB");
        p.pill(&q, 290., 416., 418., 64., WHITE.a(0.16), WHITE, 25., "tap|M5");
    }
    let y = 578.; p.round(MIC, 84., y, 42., WHITE.a(0.16), WHITE, "", "tap|N3"); if on { p.round(STOP, 222., y, 42., WHITE.a(0.16), WHITE, "", "tap|M2"); p.round(NEXT, 526., y, 42., WHITE.a(0.16), WHITE, "", "tap|M3") } p.round(if go { PAUSE } else { PLAY }, 374., y, 70., hex(SUNNY), hex(NIGHT), "", "tap|M1"); let e = b(w, "ear"); p.round(HEAD, 664., y, 42., if e { WHITE } else { WHITE.a(0.16) }, if e { hex(NIGHT) } else { WHITE }, "", "tap|N2");
}
fn music_radio(p: &mut P, w: &J) {
    let cur = if s(w, "kind") == "radio" && !matches!(s(w, "st"), "off" | "error") { w["ridx"].as_i64().unwrap_or(-1) } else { -1 };
    for (i, r) in w["radios"].as_array().into_iter().flatten().enumerate() {
        let nm = r[0].as_str().unwrap_or(""); let sub = r[1].as_str().unwrap_or("");
        let y = 152. + i as f32 * 108.; let id = format!("pick|radio|{i}"); let on = cur == i as i64;
        p.g.rr(20., y, 708., 98., 34., if on { hex(SUNNY) } else { hex(if p.l.at(&id) > 0. { 0x3a3a3c } else { PLATE }) });
        let fg = if on { hex(NIGHT) } else { WHITE };
        p.g.disc(72., y + 49., 30., if on { hex(NIGHT).a(0.14) } else { hex(hue(nm)).a(0.24) });
        p.g.icon(SHARE, 72., y + 49., 34., if on { hex(NIGHT) } else { hex(hue(nm)) });
        p.g.text(nm, 118., y + 45., 29., 650, fg, A::L, 520.);
        p.g.text(sub, 118., y + 77., 22., 500, fg.a(0.72), A::L, 520.);
        p.g.icon(if on { VOL } else { PLAY }, 686., y + 49., 28., fg.a(if on { 0.9 } else { 0.45 }));
        p.hit(20., y, 708., 98., &id);
    }
}
fn music_pod(p: &mut P, w: &J) {
    let q = s(w, "pod_q"); let busy = b(w, "pod_busy");
    let bw = if !q.is_empty() && !busy { 430. } else { 536. };
    p.g.rr(20., 152., bw, 66., 33., hex(0x242428));
    p.g.icon(KEYS, 58., 185., 26., hex(SUNNY));
    let hint = if busy { format!("正在搜索“{q}”…") } else if !q.is_empty() { format!("搜索：{q}") } else { "键盘输入搜索任意公开播客".into() };
    p.g.text(&hint, 90., 195., 24., 600, WHITE.a(0.9), A::L, bw - 104.);
    p.hit(20., 152., bw, 66., "tap|MKBPOD");
    if !q.is_empty() && !busy { p.pill("清除", 460., 158., 96., 54., WHITE.a(0.14), WHITE, 22., "tap|MPCLR"); }
    p.g.rr(568., 152., 160., 66., 33., hex(SUNNY));
    p.g.icon(MIC, 608., 185., 28., hex(NIGHT));
    p.g.text("语音", 666., 195., 25., 700, hex(NIGHT), A::M, 90.);
    p.hit(568., 152., 160., 66., "tap|MPSEARCH");
    let mut y = 236.;
    let res: Vec<&J> = w["pod_res"].as_array().into_iter().flatten().collect();
    if !res.is_empty() {
        p.t("搜索结果", 32., y + 26., 23., 650, 0.6, A::L, 300.); y += 40.;
        for (i, r) in res.iter().enumerate() {
            let nm = r[0].as_str().unwrap_or(""); let sub = r[1].as_str().unwrap_or("");
            let id = format!("pick|podr|{i}");
            p.g.rr(20., y, 708., 98., 34., hex(if p.l.at(&id) > 0. { 0x3a3a3c } else { PLATE }));
            face(p, nm, 72., y + 49., 30.);
            p.g.text(nm, 118., y + 45., 29., 650, WHITE, A::L, 530.);
            p.g.text(sub, 118., y + 77., 22., 500, WHITE.a(0.65), A::L, 530.);
            p.g.icon(GO, 690., y + 49., 26., WHITE.a(0.4));
            p.hit(20., y, 708., 98., &id); y += 108.;
        }
        y += 14.; p.t("精选中文播客", 32., y + 26., 23., 650, 0.6, A::L, 300.); y += 40.;
    } else if !busy && !q.is_empty() {
        p.t("未找到匹配播客，可试试下方精选", 32., y + 26., 23., 500, 0.65, A::L, 680.); y += 48.;
    }
    for (i, r) in w["pods"].as_array().into_iter().flatten().enumerate() {
        let nm = r[0].as_str().unwrap_or(""); let sub = r[1].as_str().unwrap_or("");
        let id = format!("pick|pod|{i}");
        p.g.rr(20., y, 708., 98., 34., hex(if p.l.at(&id) > 0. { 0x3a3a3c } else { PLATE }));
        face(p, nm, 72., y + 49., 30.);
        p.g.text(nm, 118., y + 45., 29., 650, WHITE, A::L, 530.);
        p.g.text(sub, 118., y + 77., 22., 500, WHITE.a(0.65), A::L, 530.);
        p.g.icon(GO, 690., y + 49., 26., WHITE.a(0.4));
        p.hit(20., y, 708., 98., &id); y += 108.;
    }
}
fn music_eps(p: &mut P, w: &J) {
    p.pill("← 播客列表", 20., 152., 184., 58., WHITE.a(0.14), WHITE, 24., "tap|MBACK");
    p.g.text(s(w, "pod_name"), 222., 191., 30., 700, WHITE, A::L, 500.);
    if b(w, "eps_busy") { p.t("正在拉取最新单集…", 374., 360., 30., 550, 0.7, A::M, 500.); return }
    let err = s(w, "eps_err"); if !err.is_empty() { p.g.para(err, 60., 310., 628., 28., 500, Some(hex(0xffb13d)), 3, A::M); return }
    for (i, e) in w["eps"].as_array().into_iter().flatten().enumerate() {
        let tt = e[0].as_str().unwrap_or(""); let dt = e[1].as_str().unwrap_or(""); let du = e[2].as_str().unwrap_or("");
        let y = 232. + i as f32 * 124.; let id = format!("pick|ep|{i}");
        p.g.rr(20., y, 708., 114., 32., hex(if p.l.at(&id) > 0. { 0x3a3a3c } else { PLATE }));
        p.g.para(tt, 42., y + 14., 592., 26., 600, Some(WHITE), 2, A::L);
        let meta = match (dt.is_empty(), du.is_empty()) { (false, false) => format!("{dt}  ·  {du}"), (false, true) => dt.into(), (true, false) => du.into(), _ => "公开播客单集".into() };
        p.g.text(&meta, 42., y + 99., 21., 500, WHITE.a(0.55), A::L, 540.);
        p.g.disc(676., y + 57., 26., hex(SUNNY).a(0.18)); p.g.icon(PLAY, 678., y + 57., 24., hex(SUNNY));
        p.hit(20., y, 708., 114., &id);
    }
}
// ---- earphones: teal, the pair in use is large
fn ear(p: &mut P, w: &J) {
    let v: Vec<&J> = w["devs"].as_array().into_iter().flatten().collect(); let c = v.iter().find(|d| b(d, "connected")); p.g.disc(124., 226., 84., WHITE.a(0.08)); if let Some(q) = c.and_then(|d| d["battery"].as_f64()) { p.g.arc(124., 226., 80., -90., -90. + 3.6 * q as f32, 9., hex(SUNNY)) } p.g.icon(HEAD, 124., 226., 92., if c.is_some() { hex(SUNNY) } else { WHITE.a(0.55) });
    if let Some(d) = c { p.g.para(s(d, "name"), 238., 168., 470., 36., 700, Some(WHITE), 2, A::L); p.t(&match d["battery"].as_f64() { Some(q) => format!("connected, battery {q:.0} %"), _ => "connected".into() }, 238., 280., 26., 500, 0.75, A::L, 470.) } else { p.t("Nothing connected", 238., 218., 36., 700, 1., A::L, 470.); p.t("switch yours to pairing mode", 238., 258., 26., 500, 0.75, A::L, 470.) }
    for (i, d) in v.iter().enumerate() { let y = 326. + i as f32 * 112.; let id = format!("pick|bt|{i}"); let on = b(d, "connected"); p.g.rr(20., y, 708., 102., 40., if on { hex(SUNNY) } else { hex(if p.l.at(&id) > 0. { 0x3a3a3c } else { PLATE }) }); let f = if on { hex(NIGHT) } else { WHITE }; p.g.icon(HEAD, 74., y + 51., 44., f); p.g.text(s(d, "name"), 120., y + 47., 30., 650, f, A::L, 580.); p.g.text(s(d, "line"), 120., y + 80., 24., 500, f.a(0.72), A::L, 580.); p.hit(20., y, 708., 102., &id) }
}
// ---- Wi-Fi: blue sky, white sheet with the networks
fn wifi(p: &mut P, w: &J) {
    let on = b(w, "on"); let v: Vec<&J> = w["nets"].as_array().into_iter().flatten().collect(); let me = s(w, "ssid"); let h = p.g.p.height() as f32; p.g.icon(WIFI, 110., 218., 126., WHITE.a(if on { 1. } else { 0.35 })); let join = s(w, "join"); let note = s(w, "note");
    let (a, c) = if !on { ("Wi-Fi is off".to_string(), "the hotspot has more room now".to_string()) } else if !join.is_empty() { (join.into(), "joining…".into()) } else if !me.is_empty() { (me.into(), if note.is_empty() { "connected".into() } else { note.into() }) } else { ("Not connected".into(), if note.is_empty() { "choose a network".into() } else { note.into() }) }; p.t(&a, 200., 216., 38., 700, 1., A::L, 500.); p.t(&c, 200., 256., 27., 500, 0.85, A::L, 500.); if !on { return }
    let _ = h; let d = WHITE; if v.is_empty() { p.g.text("Searching…", 374., 420., 30., 500, d.a(0.6), A::M, 400.); }
    for (i, q) in v.iter().enumerate() { let y = 326. + i as f32 * 88.; let id = format!("pick|net|{i}"); let m = s(q, "ssid"); let me = m == me; if me || p.l.at(&id) > 0. { p.g.rr(20., y + 2., 708., 82., 34., hex(if me { PLATE } else { 0x3a3a3c })) } p.g.icon(WIFI, 72., y + 43., 42., if me { hex(SUNNY) } else { WHITE.a((0.35 + n(q, "sig") * 0.65).min(1.)) }); let sub = if me { "connected" } else if b(q, "five") { "5 GHz, does not work beside the hotspot" } else if b(q, "saved") { "saved" } else { "" }; let f = if b(q, "five") && !me { d.a(0.45) } else { d }; p.g.text(m, 118., if sub.is_empty() { y + 53. } else { y + 42. }, 30., 600, f, A::L, 500.); if !sub.is_empty() { p.g.text(sub, 118., y + 71., 23., 500, d.a(0.55), A::L, 520.); } if me { p.g.icon(TICK, 684., y + 43., 36., hex(SUNNY)) } else if b(q, "sec") { p.g.icon(LOCK, 684., y + 43., 30., d.a(0.35)) } if i > 0 && !me { p.g.rr(118., y - 1., 590., 1.5, 0.7, d.a(0.07)) } p.hit(24., y, 700., 86., &id) }
}
fn join(p: &mut P, w: &J) { let l = p.l.loc; p.t(s(w, "kb"), 374., 168., 34., 700, 1., A::M, 640.); p.g.rr(30., 190., 688., 80., 40., hex(PLUS)); let t: String = if l.show { l.pw.clone() } else { "•".repeat(l.pw.chars().count()) }; let d = WHITE; if t.is_empty() { p.g.text("password", 62., 240., 30., 500, d.a(0.45), A::L, 500.); } else { let c: Vec<char> = t.chars().collect(); p.g.text(&c[c.len().saturating_sub(26)..].iter().collect::<String>(), 62., 241., 32., 600, d, A::L, 520.); } p.pill(if l.show { "hide" } else { "show" }, 596., 200., 112., 60., WHITE.a(0.14), WHITE, 26., "key|show"); p.keys(292., 74., true, if l.pw.len() < 8 { "8 or more" } else { "Join" }) }
// ---- sound: sunset, three large choices
fn sound(p: &mut P, w: &J) { let m = s(w, "m"); for (i, (k, ic, t)) in [("ring", BELL, "Ring"), ("vibrate", VIB, "Vibrate"), ("silent", MUTE, "Silent")].iter().enumerate() { let x = 24. + i as f32 * 238.; let id = format!("pick|snd|{i}"); let on = *k == m; let q = 6. * p.l.at(&id); p.g.rr(x + q, 142. + q, 224. - 2. * q, 330. - 2. * q, 60., hex(if on { SUNNY } else { PLATE })); let f = if on { hex(NIGHT) } else { WHITE }; p.g.icon(ic, x + 112., 272., 92., f); p.g.text(t, x + 112., 424., 34., 700, f, A::M, 210.); p.hit(x, 142., 224., 330., &id) }
    let (a, c) = match m { "vibrate" => ("Calls and WeChat only vibrate", "music can still be heard"), "silent" => ("Nothing rings, nothing vibrates", "the assistant answers in writing, music still plays"), _ => ("Calls ring, WeChat vibrates", "everything can be heard") }; p.t(a, 374., 548., 32., 650, 1., A::M, 680.); p.t(c, 374., 592., 26., 500, 0.85, A::M, 680.) }
// ---- ringtone: warm paper with the shape of every sound
fn ring(p: &mut P, w: &J) { let now = s(w, "now"); for (i, q) in w["list"].as_array().into_iter().flatten().enumerate() { let t = q.as_str().unwrap_or(""); let y = TOP + 4. + i as f32 * 104.; let id = format!("pick|ring|{i}"); let on = t == now; p.g.rr(20., y, 708., 94., 47., hex(if on { SUNNY } else { PLATE })); if p.l.at(&id) > 0. { p.g.rr(20., y, 708., 94., 47., WHITE.a(0.15 * p.l.at(&id))) } let f = if on { hex(NIGHT) } else { WHITE }; let off = t == "Off"; p.g.icon(if off { VIB } else { BELL }, 74., y + 47., 42., f); p.g.text(if off { "Only vibrate" } else { t }, 122., y + 58., 31., 650, f, A::L, 300.); if !off { let mut z = t.bytes().fold(7u32, |a, c| a.wrapping_mul(33).wrapping_add(c as u32)); for k in 0..18 { z = z.wrapping_mul(1103515245).wrapping_add(12345); let h = 10. + (z >> 16 & 31) as f32 * 1.3; p.g.rr(440. + k as f32 * 11., y + 47. - h / 2., 6., h, 3., f.a(0.55)) } } if on { p.g.icon(TICK, 684., y + 47., 36., f) } p.hit(20., y, 708., 94., &id) } }
// ---- guard: a radar in the dark
fn guard(p: &mut P, w: &J) { let on = b(w, "on"); let c = hex(if on { SUNNY } else { 0x8a8a8e }); for r in [150., 118., 86.] { p.g.arc(374., 270., r, 0., 360., 2.5, c.a(0.45)) } if on { p.g.arc(374., 270., 150., -70., -20., 8., c) } let q = 66. * (1. - 0.07 * p.l.at("tap|HS")); p.g.disc(374., 270., q, if on { c } else { WHITE.a(0.12) }); p.g.icon(SHIELD, 374., 270., 74., if on { hex(NIGHT) } else { WHITE }); p.hit(214., 120., 320., 310., "tap|HS"); let st = s(w, "state"); p.t(if !on { "Off" } else if st == "watching" { "Watching" } else if st == "wait" { "Leave the room" } else { "Getting ready…" }, 374., 474., 38., 700, 1., A::M, 500.); p.g.para(s(w, "line"), 60., 488., 628., 25., 500, Some(WHITE.a(0.75)), 3, A::M); p.g.rr(150., 598., 448., 66., 33., WHITE.a(0.10)); p.t("Only people", 180., 641., 28., 600, 1., A::L, 250.); let o = b(w, "people"); p.switch(484., 601., o, c, ""); p.hit(150., 594., 448., 72., "tap|HP") }
// ---- answering: AI call answering toggle and ring-delay selector (5 / 10 / 20 s)
// ---- answering: who takes the calls that nobody answers
fn answer(p: &mut P, w: &J) {
    let ai = w["ai"].as_i64().unwrap_or(-1); let on = ai >= 0; p.switch(612., 58., b(w, "on"), hex(SUNNY), "tap|AS"); let a = if on { 1. } else { 0.35 };
    for (i, (t, u, c)) in [("No AI", "simple, private", SHIELD), ("Hydrogen", "answers faster", SPARK), ("Neon", "slower, fuller", SPARK)].iter().enumerate() {
        let x = 24. + i as f32 * 237.; let me = ai == i as i64; let id = format!("pick|ai|{i}"); p.g.rr(x, 138., 226., 204., 44., if me { hex(SUNNY) } else { hex(PLATE) }); if p.l.at(&id) > 0. { p.g.rr(x, 138., 226., 204., 44., WHITE.a(0.15 * p.l.at(&id))) }
        let f = if me { hex(NIGHT) } else { WHITE }; p.g.icon(*c, x + 113., 192., 54., f); p.g.text(t, x + 113., 268., 36., 700, f, A::M, 206.); p.g.text(u, x + 113., 306., 25., 500, f.a(0.75), A::M, 206.); p.hit(x, 134., 226., 212., &id)
    }
    p.g.para(s(w, "line"), 40., 364., 668., 26., 500, Some(WHITE.a(0.8)), 3, A::L); p.t("Answers after", 40., 504., 27., 600, 0.9 * a, A::L, 400.); p.g.rr(24., 522., 700., 92., 46., WHITE.a(0.10));
    for (i, v) in [5, 10, 20].iter().enumerate() { let v = *v; let id = format!("pick|wait|{i}"); let me = on && n(w, "after") as i32 == v; let x = 24. + i as f32 * 233.3; if me { p.g.rr(x + 6., 528., 221., 80., 40., hex(SUNNY)) } let f = if me { hex(NIGHT) } else { WHITE.a(a) }; p.g.text(&format!("{v} seconds"), x + 116., 578., 29., 650, f, A::M, 210.); if on { p.hit(x, 522., 233., 92., &id) } }
}
fn power(p: &mut P, w: &J) { let (ask, go) = (s(w, "ask"), s(w, "go")); let r = if go.is_empty() { ask } else { go } == "reboot"; if !go.is_empty() { p.g.icon(if r { REDO } else { POWER }, 374., 240., 120., WHITE.a(0.9)); p.t(if r { "Restarting…" } else { "Switching off…" }, 374., 380., 46., 650, 1., A::M, 600.); p.t(if r { "ready again in about a minute" } else { "to start: hold the power button" }, 374., 428., 28., 500, 0.7, A::M, 600.); return }
    if !ask.is_empty() { p.round(if r { REDO } else { POWER }, 374., 230., 110., hex(if r { SUNNY } else { 0xf0405a }), if r { hex(NIGHT) } else { WHITE }, "", "tap|RB"); p.t(if r { "Tap to restart" } else { "Tap to switch off" }, 374., 410., 40., 700, 1., A::M, 600.); p.t(if r { "the hotspot stops for about a minute" } else { "the hotspot stops until you start the phone" }, 374., 454., 26., 500, 0.7, A::M, 660.); p.pill("Cancel", 224., 540., 300., 84., WHITE.a(0.15), WHITE, 32., "tap|LB"); return }
    p.round(REDO, 200., 320., 100., hex(SUNNY), hex(NIGHT), "", "tap|P1"); p.t("Restart", 200., 474., 32., 650, 1., A::M, 300.); p.round(POWER, 548., 320., 100., hex(0xf0405a), WHITE, "", "tap|P2"); p.t("Power off", 548., 474., 32., 650, 1., A::M, 300.) }
fn qr(p: &mut P, w: &J) { let m: Vec<&str> = w["m"].as_array().into_iter().flatten().filter_map(|q| q.as_str()).collect(); if b(w, "wait") { return } if b(w, "off") || m.is_empty() { p.g.icon(SHARE, 374., 280., 150., WHITE.a(0.6)); p.t("The hotspot is off", 374., 420., 38., 700, 1., A::M, 600.); p.t("switch it on first", 374., 464., 28., 500, 0.8, A::M, 600.); return } let c = m.len() as f32; let q = (352. / c).floor(); let z = q * c; let (x, y) = (374. - z / 2., 170.); p.g.rr(x - 30., y - 30., z + 60., z + 60., 44., WHITE); let (gk, ox, oy) = (p.g.k, p.g.ox, p.g.oy); let mut a = Paint::default(); a.set_color_rgba8(18, 16, 60, 255); a.anti_alias = false; for (j, r) in m.iter().enumerate() { for (i, t) in r.chars().enumerate() { if t == '#' { let f = |v: f32, o: f32| (v * gk + o).round(); let (x0, y0, x1, y1) = (f(x + i as f32 * q, ox), f(y + j as f32 * q, oy), f(x + (i + 1) as f32 * q, ox), f(y + (j + 1) as f32 * q, oy)); if let Some(r) = Rect::from_ltrb(x0, y0, x1, y1) { p.g.p.fill_rect(r, &a, Transform::identity(), None); } } } } p.t(s(w, "name"), 374., y + z + 82., 34., 700, 1., A::M, 660.); p.t(s(w, "pw"), 374., y + z + 122., 28., 500, 0.9, A::M, 660.) }
fn data(p: &mut P, w: &J) { for (i, (t, k)) in [("Today", "today"), ("This month", "month")].iter().enumerate() { let x = 24. + i as f32 * 356.; p.g.rr(x, 142., 344., 168., 44., hex(PLATE)); p.t(t, x + 30., 190., 27., 500, 0.75, A::L, 280.); let v = s(w, k); let (a, u) = v.split_once(' ').unwrap_or((v, "")); let z = p.g.text(a, x + 30., 272., 72., 650, if i == 0 { hex(SUNNY) } else { WHITE }, A::L, 240.) / p.g.k; p.t(u, x + 40. + z, 270., 32., 600, 0.75, A::L, 100.) } for (i, r) in w["rows"].as_array().into_iter().flatten().enumerate() { let y = 330. + i as f32 * 74.; p.t(r[0].as_str().unwrap_or(""), 34., y + 47., 28., 600, 1., A::L, 380.); p.t(r[1].as_str().unwrap_or(""), 714., y + 47., 26., 500, 0.75, A::R, 330.); p.g.rr(34., y + 73., 680., 1.5, 0.7, WHITE.a(0.12)) } }
// ---- assistant: a light in the dark that listens
fn voice(p: &mut P, w: &J) { let st = s(w, "s"); let lv = n(w, "level").min(1.); let beat = p.l.loc.beat.sin() * 0.5 + 0.5; let q = match st { "listening" => 0.35 + lv * 0.9, "thinking" => 0.35 + beat * 0.45, "speaking" => 0.45 + beat * 0.35, _ => 0.25 }; let big = matches!(st, "listening" | "load") && s(w, "text").is_empty(); let (x, y, r) = if big { (374., 280., 120.) } else { (112., 190., 40.) };
    p.g.glow(x - r * 0.3, y + r * 0.2, r * (1.5 + q), hex(0x3d7bff).a(0.75)); p.g.glow(x + r * 0.35, y - r * 0.2, r * (1.4 + q), hex(0xb04dff).a(0.70)); p.g.glow(x, y + r * 0.35, r * (1. + q * 0.6), hex(0x30e0ff).a(0.65)); p.g.glow(x, y, r * (0.62 + 0.25 * q), WHITE.a(0.85));
    let t = s(w, "text"); let ask = s(w, "ask"); if big { p.t(if st == "load" { "Getting ready…" } else { "I am listening" }, 374., 492., 36., 650, 1., A::M, 600.); p.t(if b(w, "conv") { "go on with our talk, in Chinese or English" } else { "ask me something, in Chinese or English" }, 374., 534., 26., 500, 0.6, A::M, 660.) } else if matches!(st, "listening") { p.g.para(t, 40., 268., 668., 40., 600, Some(WHITE), 6, A::L); }
    else { p.g.para(if ask.is_empty() { match st { "error" => "Something went wrong", _ => "" } } else { ask }, 196., 158., 510., 27., 600, Some(hex(0xb9c8ff)), 2, A::L); let u = if t.is_empty() { if st == "thinking" { s(w, "note") } else { "I heard nothing. Tap the microphone and try again." } } else { t }; let mut z = 34.; for q in [34., 30., 27., 25.] { z = q; if p.g.para(u, 0., 0., 668., q, 500, None, 0, A::L).1 <= 304. { break } } p.g.para(u, 40., 246., 668., z, 500, Some(WHITE.a(if t.is_empty() { 0.6 } else { 1. })), (304. / (z * 1.32)) as usize, A::L); }
    let (i, name) = match st { "listening" => (TICK, "Done"), "thinking" => (STOP, "Stop"), _ => (MIC, "Speak") }; if st != "load" { p.round(i, 374., 606., 46., if st == "thinking" { WHITE.a(0.2) } else { hex(SUNNY) }, if st == "thinking" { WHITE } else { hex(NIGHT) }, "", "voice|right"); let _ = name; } if b(w, "newable") { p.pill("New", 560., 574., 150., 64., WHITE.a(0.14), WHITE, 27., "voice|new") } if matches!(st, "listening" | "idle") { let on = b(w, "wake"); p.pill(if on { "“Hello” on" } else { "“Hello” off" }, 38., 574., 200., 64., if on { hex(SUNNY) } else { WHITE.a(0.14) }, if on { hex(NIGHT) } else { WHITE }, 26., "voice|wake") } }
