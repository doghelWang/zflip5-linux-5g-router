//! Drawing for the outer screen: own code on top of tiny-skia (shapes) and cosmic-text (letters).
use cosmic_text::{Align, Attrs, Buffer, Color as TC, Ellipsize, EllipsizeHeightLimit, Family, FontSystem, Metrics, Shaping, SwashCache, Weight, Wrap};
use tiny_skia::*;
pub const W: u32 = 748;
pub const H: u32 = 720;
#[derive(Clone, Copy)]
pub struct C(pub u8, pub u8, pub u8, pub f32);
/// the letters of the Cinema look (Manrope, SIL Open Font License, see font/OFL-Manrope.txt)
const MANROPE: [&[u8]; 6] = [include_bytes!("font/Manrope_300Light.ttf"), include_bytes!("font/Manrope_400Regular.ttf"), include_bytes!("font/Manrope_500Medium.ttf"), include_bytes!("font/Manrope_600SemiBold.ttf"), include_bytes!("font/Manrope_700Bold.ttf"), include_bytes!("font/Manrope_800ExtraBold.ttf")];
pub const SUNNY: u32 = 0xffc53d; pub const PLATE: u32 = 0x1c1c1e; pub const NIGHT: u32 = 0x0b0b0c;
pub const WHITE: C = C(255, 255, 255, 1.);
impl C {
    pub fn a(self, a: f32) -> C { C(self.0, self.1, self.2, self.3 * a) }
    fn sk(self) -> Color { Color::from_rgba8(self.0, self.1, self.2, (self.3.clamp(0., 1.) * 255.) as u8) }
}
pub fn hex(v: u32) -> C { C((v >> 16) as u8, (v >> 8) as u8, v as u8, 1.) }
#[derive(Clone, Copy, PartialEq)]
pub enum A { L, M, R }
/// k, ox, oy: everything is drawn a little smaller around the middle, so nothing lies under the round corners
pub struct Gfx { pub p: Pixmap, fs: FontSystem, sw: SwashCache, pub k: f32, pub ox: f32, pub oy: f32, pub ff: &'static str }
fn paint(c: C) -> Paint<'static> { let mut p = Paint::default(); p.set_color(c.sk()); p.anti_alias = true; p }
/// a corner that is rounder than a circle arc: runs softly into the sides
pub fn squircle(x: f32, y: f32, w: f32, h: f32, r: f32) -> Path {
    if r >= w.min(h) / 2. - 0.01 {      // a real half circle at the ends
        let r = w.min(h) / 2.; let k = r * 0.44772; let (x2, y2) = (x + w, y + h); let mut b = PathBuilder::new(); b.move_to(x + r, y); b.line_to(x2 - r, y); b.cubic_to(x2 - k, y, x2, y + k, x2, y + r); b.line_to(x2, y2 - r); b.cubic_to(x2, y2 - k, x2 - k, y2, x2 - r, y2);
        b.line_to(x + r, y2); b.cubic_to(x + k, y2, x, y2 - k, x, y2 - r); b.line_to(x, y + r); b.cubic_to(x, y + k, x + k, y, x + r, y); b.close(); return b.finish().unwrap()
    }
    let r = r.min(w / 2.).min(h / 2.); let e = (r * 1.28).min(w / 2.).min(h / 2.); let k = e * 0.18; let (x2, y2) = (x + w, y + h);
    let mut b = PathBuilder::new();
    b.move_to(x + e, y); b.line_to(x2 - e, y); b.cubic_to(x2 - k, y, x2, y + k, x2, y + e); b.line_to(x2, y2 - e); b.cubic_to(x2, y2 - k, x2 - k, y2, x2 - e, y2);
    b.line_to(x + e, y2); b.cubic_to(x + k, y2, x, y2 - k, x, y2 - e); b.line_to(x, y + e); b.cubic_to(x, y + k, x + k, y, x + e, y); b.close(); b.finish().unwrap()
}
/// "M x y L x y C ... Z" and "O cx cy r" (circle), coordinates in a 24 x 24 field
pub fn path(s: &str) -> Path {
    let t: Vec<&str> = s.split_whitespace().collect(); let mut b = PathBuilder::new(); let mut i = 0; let mut op = "M";
    while i < t.len() {
        if t[i].chars().next().unwrap().is_ascii_alphabetic() { op = t[i]; i += 1; if op == "Z" { b.close(); continue; } }
        let mut n = |k: usize| { let v: Vec<f32> = t[i..i + k].iter().map(|q| q.parse().unwrap()).collect(); i += k; v };
        match op { "M" => { let v = n(2); b.move_to(v[0], v[1]); op = "L" } "L" => { let v = n(2); b.line_to(v[0], v[1]) } "Q" => { let v = n(4); b.quad_to(v[0], v[1], v[2], v[3]) } "C" => { let v = n(6); b.cubic_to(v[0], v[1], v[2], v[3], v[4], v[5]) } "O" => { let v = n(3); b.push_circle(v[0], v[1], v[2]) } _ => panic!("{op}") }
    }
    b.finish().unwrap()
}
impl Gfx {
    /// without letters
    pub fn bare() -> Self { let db = cosmic_text::fontdb::Database::new(); Gfx { p: Pixmap::new(W, H).unwrap(), fs: FontSystem::new_with_locale_and_db("en-US".into(), db), sw: SwashCache::new(), k: 1., ox: 0., oy: 0., ff: "Inter" } }
    pub fn new() -> Self {
        let mut db = cosmic_text::fontdb::Database::new();
        for d in ["/usr/share/fonts/opentype/inter", "/usr/share/fonts/truetype/inter"] { db.load_fonts_dir(d) }
        for f in ["/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc", "/usr/share/fonts/opentype/noto/NotoSansCJK-Bold.ttc", "/usr/share/fonts/truetype/noto/NotoColorEmoji.ttf"] { let _ = db.load_font_file(f); }
        for f in MANROPE { db.load_font_data(f.to_vec()) }
        db.set_sans_serif_family("Inter"); let fs = FontSystem::new_with_locale_and_db("en-US".into(), db); Gfx { p: Pixmap::new(W, H).unwrap(), fs, sw: SwashCache::new(), k: 1., ox: 0., oy: 0., ff: "Inter" }
    }
    pub fn t(&self) -> Transform { Transform::from_row(self.k, 0., 0., self.k, self.ox, self.oy) }
    pub fn blank(&mut self, w: u32, h: u32) -> Pixmap { std::mem::replace(&mut self.p, Pixmap::new(w, h).unwrap()) }
    pub fn clear(&mut self) { self.p.fill(Color::TRANSPARENT) }
    pub fn fill(&mut self, q: &Path, c: C) { let t = self.t(); self.p.fill_path(q, &paint(c), FillRule::Winding, t, None); }
    pub fn rr(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, c: C) { self.fill(&squircle(x, y, w, h, r), c) }
    pub fn grad(&mut self, q: &Path, a: (f32, f32), b: (f32, f32), c: C, d: C) {
        let mut p = Paint::default(); p.anti_alias = true;
        p.shader = LinearGradient::new(Point::from_xy(a.0, a.1), Point::from_xy(b.0, b.1), vec![GradientStop::new(0., c.sk()), GradientStop::new(1., d.sk())], SpreadMode::Pad, Transform::identity()).unwrap();
        let t = self.t(); self.p.fill_path(q, &p, FillRule::Winding, t, None);
    }
    pub fn glow(&mut self, x: f32, y: f32, r: f32, c: C) {
        let mut p = Paint::default(); let z = Point::from_xy(x, y);
        p.shader = RadialGradient::new(z, 0., z, r, vec![GradientStop::new(0., c.sk()), GradientStop::new(0.45, c.a(0.45).sk()), GradientStop::new(1., c.a(0.).sk())], SpreadMode::Pad, Transform::identity()).unwrap();
        if let Some(q) = Rect::from_xywh(x - r, y - r, 2. * r, 2. * r) { let t = self.t(); self.p.fill_rect(q, &p, t, None); }
    }
    pub fn line(&mut self, q: &Path, w: f32, c: C, t: Transform) { let s = Stroke { width: w, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() }; let t = self.t().pre_concat(t); self.p.stroke_path(q, &paint(c), &s, t, None); }
    /// icon in the 24 field: "S" outlines, "F" filled parts, separated by |
    pub fn icon(&mut self, s: &str, cx: f32, cy: f32, size: f32, c: C) {
        let k = size / 24.; let t = Transform::from_translate(cx - size / 2., cy - size / 2.).pre_scale(k, k);
        for part in s.split('|') { let (m, d) = part.trim().split_at(1); let q = path(d); if m == "F" { let t = self.t().pre_concat(t); self.p.fill_path(&q, &paint(c), FillRule::EvenOdd, t, None); } else { self.line(&q, 2., c, t) } }
    }
    pub fn arc(&mut self, cx: f32, cy: f32, r: f32, from: f32, to: f32, w: f32, c: C) {
        let mut b = PathBuilder::new(); let n = 48; for i in 0..=n { let a = (from + (to - from) * i as f32 / n as f32).to_radians(); let (x, y) = (cx + r * a.cos(), cy + r * a.sin()); if i == 0 { b.move_to(x, y) } else { b.line_to(x, y) } }
        self.line(&b.finish().unwrap(), w, c, Transform::identity())
    }
    /// Single-line text with automatic CJK fallback and ellipsis truncation.
    /// Collapses embedded `\r`/`\n` into single spaces because `cosmic_text` with `Wrap::None`
    /// + `Lines(1)` otherwise renders hard line breaks vertically into adjacent list rows.
    pub fn text(&mut self, s: &str, x: f32, y: f32, z: f32, wt: u16, c: C, al: A, max: f32) -> f32 {
        let clean: std::borrow::Cow<str> = if s.contains(['\n', '\r']) { std::borrow::Cow::Owned(s.split_whitespace().collect::<Vec<_>>().join(" ")) } else { std::borrow::Cow::Borrowed(s) };
        let s = clean.as_ref();
        let (x, y, z, max) = (x * self.k + self.ox, y * self.k + self.oy, z * self.k, max * self.k);
        let mut b = Buffer::new(&mut self.fs, Metrics::new(z, z * 1.25)); b.set_wrap(Wrap::None); b.set_ellipsize(Ellipsize::End(EllipsizeHeightLimit::Lines(1))); b.set_size(Some(max), None);
        b.set_text(s, &Attrs::new().family(if s.chars().any(|q| q > '\u{2e7f}') { Family::Name("Noto Sans CJK SC") } else { Family::Name(self.ff) }).weight(Weight(if s.is_ascii() { wt } else if wt > 550 { 700 } else { 400 })), Shaping::Advanced, Some(Align::Left)); b.shape_until_scroll(&mut self.fs, false);
        let w = b.layout_runs().map(|r| r.line_w).fold(0., f32::max); let x0 = match al { A::L => x, A::M => x - w / 2., A::R => x - w }; let y0 = y - z * 0.98;
        let (pw, ph) = (self.p.width() as i32, self.p.height() as i32); let px = self.p.pixels_mut();
        b.draw(&mut self.fs, &mut self.sw, TC::rgba(c.0, c.1, c.2, 255), |gx, gy, gw, gh, q| for i in 0..gw as i32 { for j in 0..gh as i32 {
            let (u, v) = (x0.round() as i32 + gx + i, y0.round() as i32 + gy + j); if u < 0 || v < 0 || u >= pw || v >= ph { continue }
            let a = q.a() as f32 / 255. * c.3; if a <= 0. { continue } let o = &mut px[(v * pw + u) as usize]; let f = |s: u8, d: u8| (s as f32 * a + d as f32 * (1. - a)).round() as u8; let al = f(255, o.alpha());
            let (r, g, bl) = (f(q.r(), o.red()).min(al), f(q.g(), o.green()).min(al), f(q.b(), o.blue()).min(al)); *o = PremultipliedColorU8::from_rgba(r, g, bl, al).unwrap();
        } }); w
    }
    /// text over several lines, y = its top. lines 0 = as many as needed. Returns width and height; draws only with a colour
    pub fn para(&mut self, s: &str, x: f32, y: f32, w: f32, z: f32, wt: u16, c: Option<C>, lines: usize, al: A) -> (f32, f32) {
        let (px_, py_, z, w) = (x * self.k + self.ox, y * self.k + self.oy, z * self.k, w * self.k); let k = self.k; let lh = (z * 1.32).round();
        // too long: cut at the end of the last line that is allowed
        let mut s = s.to_string(); let old = lines > 0 && s.contains('\n'); let mut b; loop {
            b = Buffer::new(&mut self.fs, Metrics::new(z, lh)); b.set_wrap(Wrap::WordOrGlyph); if old { b.set_ellipsize(Ellipsize::End(EllipsizeHeightLimit::Lines(lines))); } b.set_size(Some(w), None);
            b.set_text(&s, &Attrs::new().family(if s.chars().any(|q| q > '\u{2e7f}') { Family::Name("Noto Sans CJK SC") } else { Family::Name(self.ff) }).weight(Weight(if s.chars().all(|c| c.is_ascii() || c == '…') { wt } else if wt > 550 { 700 } else { 400 })), Shaping::Advanced, Some(match al { A::L => Align::Left, A::M => Align::Center, A::R => Align::Right })); b.shape_until_scroll(&mut self.fs, false);
            if lines == 0 || old || b.layout_runs().count() <= lines { break } let end = b.layout_runs().nth(lines - 1).and_then(|r| r.glyphs.iter().map(|g| g.end).max()).unwrap_or(0).min(s.len()); let end = (0..=end).rev().find(|e| s.is_char_boundary(*e)).unwrap_or(0); let cut = end < s.trim_end_matches('…').len(); let mut q: String = s[..end].trim_end_matches('…').to_string(); if !cut || s.ends_with('…') { q.pop(); } q.pop(); q.pop(); if q.is_empty() { break } s = format!("{}…", q.trim_end()); }
        let (mut mw, mut n) = (0f32, 0); for r in b.layout_runs() { mw = mw.max(r.line_w); n += 1; } if let Some(c) = c { let (pw, ph) = (self.p.width() as i32, self.p.height() as i32); let px = self.p.pixels_mut();
            b.draw(&mut self.fs, &mut self.sw, TC::rgba(c.0, c.1, c.2, 255), |gx, gy, gw, gh, q| for i in 0..gw as i32 { for j in 0..gh as i32 { let (u, v) = (px_.round() as i32 + gx + i, py_.round() as i32 + gy + j); if u < 0 || v < 0 || u >= pw || v >= ph { continue } let a = q.a() as f32 / 255. * c.3; if a <= 0. { continue }
                let o = &mut px[(v * pw + u) as usize]; let f = |s: u8, d: u8| (s as f32 * a + d as f32 * (1. - a)).round() as u8; let al = f(255, o.alpha()); let (r, g, bl) = (f(q.r(), o.red()).min(al), f(q.g(), o.green()).min(al), f(q.b(), o.blue()).min(al)); *o = PremultipliedColorU8::from_rgba(r, g, bl, al).unwrap(); } }); }
        (mw / k, n as f32 * lh / k)
    }
    pub fn turned(&mut self, s: &str, cx: f32, cy: f32, size: f32, c: C, deg: f32) { let k = size / 24.; let t = self.t().pre_concat(Transform::from_rotate_at(deg, cx, cy)).pre_translate(cx - size / 2., cy - size / 2.).pre_scale(k, k); let q = path(&s[1..]); self.p.fill_path(&q, &paint(c), FillRule::EvenOdd, t, None); }
    pub fn disc(&mut self, x: f32, y: f32, r: f32, c: C) { self.rr(x - r, y - r, 2. * r, 2. * r, r, c) }
}
/// blurred copy, made at a quarter of the size: fast and softer
pub fn soft(p: &Pixmap) -> Pixmap {
    let (w, h) = (W as usize / 4, H as usize / 4); let s = p.data(); let mut d = vec![0u8; w * h * 4]; let l = W as usize * 4;
    for y in 0..h { for x in 0..w { for c in 0..4 { let mut q = 0u32; for j in 0..4 { for i in 0..4 { q += s[(y * 4 + j) * l + (x * 4 + i) * 4 + c] as u32 } } d[(y * w + x) * 4 + c] = (q / 16) as u8; } } }
    let mut t = d.clone(); for _ in 0..3 { pass(&d, &mut t, w, h, 6, 4, w * 4); pass(&t, &mut d, h, w, 6, w * 4, 4); }
    let mut o = Pixmap::new(W, H).unwrap(); let q = o.data_mut();
    for y in 0..H as usize { let fy = ((y as f32 + 0.5) / 4. - 0.5).max(0.); let y0 = (fy as usize).min(h - 1); let y1 = (y0 + 1).min(h - 1); let v = ((fy - y0 as f32) * 256.) as u32;
        for x in 0..W as usize { let fx = ((x as f32 + 0.5) / 4. - 0.5).max(0.); let x0 = (fx as usize).min(w - 1); let x1 = (x0 + 1).min(w - 1); let u = ((fx - x0 as f32) * 256.) as u32;
            for c in 0..4 { let g = |x: usize, y: usize| d[(y * w + x) * 4 + c] as u32; let a = g(x0, y0) * (256 - u) + g(x1, y0) * u; let b = g(x0, y1) * (256 - u) + g(x1, y1) * u; q[(y * W as usize + x) * 4 + c] = ((a * (256 - v) + b * v) >> 16) as u8; } } }
    o
}
fn pass(s: &[u8], o: &mut [u8], n: usize, m: usize, r: usize, step: usize, line: usize) {
    let k = (2 * r + 1) as u32;
    for j in 0..m { for ch in 0..4 { let b = j * line + ch; let at = |i: isize| s[b + i.clamp(0, n as isize - 1) as usize * step] as u32; let mut q: u32 = (-(r as isize)..=r as isize).map(at).sum(); for i in 0..n as isize { o[b + i as usize * step] = (q / k) as u8; q = q + at(i + r as isize + 1) - at(i - r as isize); } } }
}
