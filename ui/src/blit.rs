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
    let (ya, yb) = (y0.max(0).max(dy), y1.min(H as i32).min(sh + dy)); if ya >= yb { return }
    crate::par::bands(&mut d[(ya * w) as usize..(yb * w) as usize], W as usize, |b, rows| for (i, row) in rows.chunks_exact_mut(W as usize).enumerate() { let y = ya + (b + i) as i32;
        let (o, n) = (dx.max(0), w - dx.abs()); let so = ((y - dy) * w + (-dx).max(0)) as usize; let q = &s[so..so + n as usize]; let r = &mut row[o as usize..][..n as usize];
        for (r, &q) in r.iter_mut().zip(q) { if q == 0 { continue } if a == 256 { *r = if q >> 24 == 255 { q } else { over(*r, q) } } else { *r = over(*r, mul(q, a)) } }
    });
}
/// an opaque picture, smaller, around the point cx cy
pub fn zoom(d: &mut [u32], s: &[u32], k: f32, cx: f32, cy: f32, a: f32) {
    let a = (a.clamp(0., 1.) * 256.) as u32; if a == 0 { return } let (w, h) = (W as i32, H as i32); let inv = 1. / k;
    let (x0, y0) = (cx - cx * k, cy - cy * k); let (x1, y1) = (x0 + W as f32 * k, y0 + H as f32 * k); let st = (inv * 256.) as i32; let r = 56. * k;
    let (ya, yb) = ((y0.ceil() as i32).max(0), (y1 as i32).min(h)); if ya >= yb { return }
    crate::par::bands(&mut d[(ya * w) as usize..(yb * w) as usize], W as usize, |b, rows| for (i, row) in rows.chunks_exact_mut(W as usize).enumerate() { let y = ya + (b + i) as i32;
        let e = (r - (y as f32 - y0).min(y1 - y as f32)).max(0.); let cut = r - (r * r - e * e).max(0.).sqrt();
        let v = (((y as f32 - y0) * inv) * 256.) as i32; let (v0, vf) = ((v >> 8).min(h - 2), (v & 255) as u32); let xa = ((x0 + cut).ceil() as i32).max(0); let xe = ((x1 - cut) as i32).min(w); let mut u = (((xa as f32 - x0) * inv) * 256.) as i32;
        for x in xa..xe {
            let (u0, uf) = ((u >> 8).clamp(0, w - 2), (u & 255) as u32); u += st; let i = (v0 * w + u0) as usize; let m = |a: u32, b: u32, f: u32| mul(a, 256 - f).wrapping_add(mul(b, f));
            let q = m(m(s[i], s[i + 1], uf), m(s[i + w as usize], s[i + w as usize + 1], uf), vf); let o = &mut row[x as usize]; *o = if a == 256 { q } else { mul(*o, 256 - a).wrapping_add(mul(q, a)) } | 0xff000000;
        }
    });
}
pub fn dim(d: &mut [u32], a: f32) { let k = (256. * (1. - a.clamp(0., 1.))) as u32; crate::par::bands(d, W as usize, |_, d| for p in d { *p = mul(*p, k) | 0xff000000 }) }
/// turned as the glass is built in. The strip beside the cameras stays black when the phone is the other way up
pub fn turn(o: &mut [u32], s: &[u32], flip: bool) {
    let w = W as usize; let c = |p: u32| (p & 0xff00) | (p >> 16 & 255) | (p & 255) << 16;
    // a row of the glass (736 long) is a column of the picture
    crate::par::bands(&mut o[..w * 736], 736, |r0, o| { let n = o.len() / 736; for by in (0..720).step_by(16) { for br in (0..n).step_by(16) { for a in by..by + 16 {
        if flip { let r = &s[(719 - a) * w..]; for i in br..n.min(br + 16) { o[i * 736 + a] = c(r[r0 + i]) } }
        else if a >= 54 { let r = &s[(a - 54) * w..]; for i in br..n.min(br + 16) { o[i * 736 + a] = c(r[w - 1 - r0 - i]) } }
        else { for i in br..n.min(br + 16) { o[i * 736 + a] = 0 } }
    } } } });
}

/// what is on the glass, turned back
pub fn unturn(o: &mut [u32], s: &[u32], flip: bool) { let w = W as usize; let c = |p: u32| (p & 0xff00) | (p >> 16 & 255) | (p & 255) << 16 | 0xff000000; for y in 0..H as usize { for x in 0..w { o[y * w + x] = c(if flip { s[x * 736 + 719 - y] } else { s[(w - 1 - x) * 736 + (y + 54).min(735)] }) } } }
/// a small picture (width sw) at dx, dy; dark 0..1 takes light away
pub fn put(d: &mut [u32], s: &[u32], sw: usize, dx: i32, dy: i32, dark: f32, y1: i32) {
    let (w, sw_) = (W as i32, sw as i32); let sh = (s.len() / sw) as i32; let k = (256. * (1. - dark.clamp(0., 1.))) as u32; let (x0, x1) = (dx.max(0), (dx + sw_).min(w)); if x0 >= x1 { return }
    for y in dy.max(0)..y1.min(H as i32).min(dy + sh) { let q = &s[((y - dy) * sw_ + x0 - dx) as usize..][..(x1 - x0) as usize]; let r = &mut d[(y * w + x0) as usize..][..(x1 - x0) as usize]; for (r, &q) in r.iter_mut().zip(q) { if q == 0 { continue } let p = if k == 256 { q } else { (mul(q, k) & 0xffffff) | (q & 0xff000000) }; *r = if q >> 24 == 255 { p } else { over(*r, p) } } }
}
/// the picture ends in round corners on the black glass
pub fn corners(d: &mut [u32], r: f32) { let (w, h) = (W as usize, H as usize); let n = r as usize; for y in 0..n { for x in 0..n { let e = ((r - x as f32 - 0.5).powi(2) + (r - y as f32 - 0.5).powi(2)).sqrt() - r + 0.5; if e <= 0. { if x > n / 3 { break } continue } let k = (256. * (1. - e.min(1.))) as u32; for i in [y * w + x, y * w + w - 1 - x, (h - 1 - y) * w + x, (h - 1 - y) * w + w - 1 - x] { d[i] = mul(d[i], k) | 0xff000000 } } } }
