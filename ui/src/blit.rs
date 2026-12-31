//! Laying finished pictures over each other, quickly. All pixels: premultiplied R G B A in one u32 (R lowest).
use crate::gfx::{H, W};
pub const N: usize = (W * H) as usize;
#[inline(always)]
fn mul(p: u32, a: u32) -> u32 { let x = ((p & 0xff00ff) * a) >> 8 & 0xff00ff; let y = ((p >> 8 & 0xff00ff) * a) & 0xff00ff00; x | y }
#[inline(always)]
pub fn over(d: u32, s: u32) -> u32 { s.wrapping_add(mul(d, 256 - (s >> 24) - (s >> 31))) }
pub fn px(p: &tiny_skia::Pixmap) -> &[u32] { let b = p.data(); assert!(b.as_ptr() as usize % 4 == 0); unsafe { std::slice::from_raw_parts(b.as_ptr() as *const u32, b.len() / 4) } }
/// picture s (width W, any height) at dx, dy; a 0..1; only the rows y0..y1 are touched
pub fn lay(d: &mut [u32], s: &[u32], dx: i32, dy: i32, a: f32, y0: i32, y1: i32) {
    let w = W as i32; let sh = (s.len() / W as usize) as i32; let a = (a.clamp(0., 1.) * 256.) as u32; if a == 0 || dx.abs() >= w { return }
    for y in y0.max(0).max(dy)..y1.min(H as i32).min(sh + dy) {
        let (o, n) = (dx.max(0), w - dx.abs()); let so = ((y - dy) * w + (-dx).max(0)) as usize; let q = &s[so..so + n as usize]; let r = &mut d[(y * w + o) as usize..][..n as usize];
        for (r, &q) in r.iter_mut().zip(q) { if q == 0 { continue } if a == 256 { *r = if q >> 24 == 255 { q } else { over(*r, q) } } else { *r = over(*r, mul(q, a)) } }
    }
}
/// an opaque picture, smaller, around the point cx cy
pub fn zoom(d: &mut [u32], s: &[u32], k: f32, cx: f32, cy: f32, a: f32) {
    let a = (a.clamp(0., 1.) * 256.) as u32; if a == 0 { return } let (w, h) = (W as i32, H as i32); let inv = 1. / k;
    let (x0, y0) = (cx - cx * k, cy - cy * k); let (x1, y1) = (x0 + W as f32 * k, y0 + H as f32 * k); let st = (inv * 256.) as i32; let r = 56. * k;
    for y in (y0.ceil() as i32).max(0)..(y1 as i32).min(h) {
        let e = (r - (y as f32 - y0).min(y1 - y as f32)).max(0.); let cut = r - (r * r - e * e).max(0.).sqrt();
        let v = (((y as f32 - y0) * inv) * 256.) as i32; let (v0, vf) = ((v >> 8).min(h - 2), (v & 255) as u32); let xa = ((x0 + cut).ceil() as i32).max(0); let xe = ((x1 - cut) as i32).min(w); let mut u = (((xa as f32 - x0) * inv) * 256.) as i32;
        for x in xa..xe {
            let (u0, uf) = ((u >> 8).clamp(0, w - 2), (u & 255) as u32); u += st; let i = (v0 * w + u0) as usize; let m = |a: u32, b: u32, f: u32| mul(a, 256 - f).wrapping_add(mul(b, f));
            let q = m(m(s[i], s[i + 1], uf), m(s[i + w as usize], s[i + w as usize + 1], uf), vf); let o = &mut d[(y * w + x) as usize]; *o = if a == 256 { q } else { mul(*o, 256 - a).wrapping_add(mul(q, a)) } | 0xff000000;
        }
    }
}
pub fn dim(d: &mut [u32], a: f32) { let k = (256. * (1. - a.clamp(0., 1.))) as u32; for p in d.iter_mut() { *p = mul(*p, k) | 0xff000000 } }
/// turned as the glass is built in. The strip beside the cameras stays black when the phone is the other way up
pub fn turn(o: &mut [u32], s: &[u32], flip: bool) {
    let w = W as usize; let c = |p: u32| (p & 0xff00) | (p >> 16 & 255) | (p & 255) << 16;
    for by in (0..720).step_by(16) { for bx in (0..w).step_by(16) { for a in by..by + 16 {
        if flip { let r = &s[(719 - a) * w..]; for x in bx..w.min(bx + 16) { o[x * 736 + a] = c(r[x]) } }
        else if a >= 54 { let r = &s[(a - 54) * w..]; for x in bx..w.min(bx + 16) { o[(w - 1 - x) * 736 + a] = c(r[x]) } }
        else { for x in bx..w.min(bx + 16) { o[(w - 1 - x) * 736 + a] = 0 } }
    } } }
}
