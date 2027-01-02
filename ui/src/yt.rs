//! The YouTube app, redesigned in official YouTube mobile dark style: YouTube Red accent, category filter chips,
//! full-width 16:9 HD vertical feed with channel avatars, 4-tab bottom navigation (Home / Search / Subs / You),
//! docked YouTube mini-player, and an authentic Watch Page with top-anchored 16:9 player, video info, action pills, and Up Next.
use super::*; use std::{collections::{HashMap, HashSet}, sync::mpsc};
pub const WWW: &str = "https://www.youtube.com"; pub const PH: usize = 720;
/// the part of the glass that is free when the phone is not turned over, and the height of the 16:9 film
const FREE: usize = 666; const FH: usize = 421; const MID: usize = (FREE - FH) / 2;
/// Official YouTube mobile dark palette
const YT_BG: u32 = 0x0f0f0f; const YT_BG_PX: u32 = 0xff0f0f0f; const YT_SURF: u32 = 0x212121;
const YT_CHIP: u32 = 0x272727; const YT_CHIP_H: u32 = 0x3f3f3f; const YT_RED: u32 = 0xff0000;
const YT_SUB: C = C(170, 170, 170, 1.); const YT_DIM: C = C(130, 130, 130, 1.);
/// 24x24 icons
const FIND: &str = "S O 10.5 10.5 6.5 M 15.5 15.5 L 20 20";
const RE: &str = "S M 6 8 C 8.5 4.5 14 3.8 17.3 7 C 20.6 10.4 20 15.8 16 18.4 C 12.5 20.6 8 19.6 5.8 16.2 M 5.5 3.8 L 5.8 8.3 L 10.2 8";
const FF: &str = "S M 18 8 C 15.5 4.5 10 3.8 6.7 7 C 3.4 10.4 4 15.8 8 18.4 C 11.5 20.6 16 19.6 18.2 16.2 M 18.5 3.8 L 18.2 8.3 L 13.8 8";
const DOWN: &str = "S M 5.4 9.4 L 12 16 L 18.6 9.4";
const FULL: &str = "S M 4 9 L 4 4 L 9 4 M 15 4 L 20 4 L 20 9 M 20 15 L 20 20 L 15 20 M 9 20 L 4 20 L 4 15";
const LESS: &str = "S M 9 4 L 9 9 L 4 9 M 20 9 L 15 9 L 15 4 M 15 20 L 15 15 L 20 15 M 4 15 L 9 15 L 9 20";
const X: &str = "S M 6 6 L 18 18 M 18 6 L 6 18";
const HOME_ON: &str = "F M 4 10.5 L 12 4 L 20 10.5 L 20 20 L 14.5 20 L 14.5 13.8 L 9.5 13.8 L 9.5 20 L 4 20 Z";
const HOME_OFF: &str = "S M 4 10.5 L 12 4 L 20 10.5 L 20 20 L 14.5 20 L 14.5 14 L 9.5 14 L 9.5 20 L 4 20 Z";
const SUBS_IC: &str = "S M 6 4 L 18 4 M 4 7.5 L 20 7.5 M 3 11 L 21 11 L 21 20 L 3 20 Z|F M 10 13.5 L 15.5 15.5 L 10 17.5 Z";
const YOU_IC: &str = "S O 12 12 9 O 12 9.4 3 M 6.4 18.8 C 8.2 15.6 15.8 15.6 17.6 18.8";
const CC_IC: &str = "S M 3 6 L 21 6 L 21 18 L 3 18 Z M 10.4 10.2 C 9.4 9.2 7.4 9.6 7.4 12 C 7.4 14.4 9.4 14.8 10.4 13.8 M 16.6 10.2 C 15.6 9.2 13.6 9.6 13.6 12 C 13.6 14.4 15.6 14.8 16.6 13.8";
const SPD_IC: &str = "S O 12 12 8.5 M 12 12 L 16.5 8.5";
const NEXT_IC: &str = "S M 3.5 6.5 L 15.5 6.5 M 3.5 11.5 L 15.5 11.5 M 3.5 16.5 L 10.5 16.5|F M 14 13.5 L 20.5 16.8 L 14 20 Z";
const HEART_IC: &str = "S M 12 19.5 C 6 15.5 3.5 12 3.5 8.8 C 3.5 6.2 5.5 4.5 7.8 4.5 C 9.6 4.5 11 5.5 12 7 C 13 5.5 14.4 4.5 16.2 4.5 C 18.5 4.5 20.5 6.2 20.5 8.8 C 20.5 12 18 15.5 12 19.5 Z";
const AVATARS: [u32; 10] = [0xd93025, 0x1a73e8, 0x188038, 0xe37400, 0x9334e6, 0x00897b, 0xc2185b, 0x3949ab, 0x6d4c41, 0x0277bd];

pub const PAGE: &str = r#"(()=>{if(window.__f5a||top!==window||!/(^|\.)youtube\.com$/.test(location.hostname))return;window.__f5a=1;
const $=(s,r)=>(r||document).querySelector(s),$$=(s,r)=>[...(r||document).querySelectorAll(s)],P=()=>document.getElementById('movie_player'),T=e=>((e&&(e.innerText||e.textContent))||'').trim();
const st=document.createElement('style');st.textContent=`html[f5w] #movie_player{position:fixed!important;left:0!important;top:0!important;width:100vw!important;height:var(--f5h,421px)!important;z-index:2147483000!important;background:#000!important}html[f5w] #movie_player .html5-video-container{width:100%!important;height:100%!important}html[f5w] #movie_player video{left:0!important;top:0!important;width:100%!important;height:100%!important;object-fit:var(--f5f,contain)!important}html[f5w] #movie_player:not(.ad-showing) :is(.ytp-chrome-bottom,.ytp-chrome-top,.ytp-gradient-top,.ytp-gradient-bottom,.ytp-pause-overlay,.ytp-ce-element,.ytp-cards-button,.ytp-cards-teaser,.iv-branding,.ytp-watermark,.ytp-endscreen-content,.ytp-videowall-still,.ytp-fullscreen-grid,.ytp-overlays-container,.ytp-suggested-action,.ytp-large-play-button,.ytp-bezel-text-wrapper,.ytp-bezel){display:none!important}::-webkit-scrollbar{width:0;height:0}ytd-miniplayer,tp-yt-iron-overlay-backdrop{display:none!important}`;
const put=()=>(document.head||document.documentElement).append(st);document.head?put():addEventListener('DOMContentLoaded',put);
const BOX='ytd-rich-item-renderer,ytd-video-renderer,yt-lockup-view-model,ytd-compact-video-renderer,ytd-playlist-video-renderer,ytd-grid-video-renderer,ytd-search-pyv-renderer';
const far=e=>{for(const x of $$('#progress,[class*="rogressBar"],[class*="rogress-bar"]',e)){const w=parseFloat(x.style&&x.style.width);if(w>0)return Math.round(w)}return 0};
const list=()=>{const w=location.pathname==='/watch';const r=w?$('ytd-watch-next-secondary-results-renderer'):$$('ytd-page-manager > *').find(e=>!e.hasAttribute('hidden'));if(!r)return[];const s=new Set(),o=[];
for(const a of $$('a[href*="/watch?v="]',r)){const id=(a.href.match(/[?&]v=([\w-]{11})/)||[])[1];if(!id||s.has(id))continue;const e=a.closest(BOX);if(!e)continue;s.add(id);const te=$('#video-title',e),h=$('h3',e);const t=(te&&(te.getAttribute('title')||T(te)))||(h&&(h.getAttribute('title')||T(h)))||'';if(!t){s.delete(id);continue}
const rows=$$('[class*="MetadataRow"],[class*="metadata-row"]',e).filter((x,i,l)=>!l.some(y=>y!==x&&y.contains(x))).map(x=>T(x).replace(/\s*\n\s*/g,' '));const c=T($('ytd-channel-name #text,ytd-channel-name a',e))||rows[0]||'';const m=$$('#metadata-line span.inline-metadata-item,#video-info span',e).map(T).filter(x=>x&&x!=='•').join('  ·  ')||rows[1]||'';
const d=$$('badge-shape,ytd-thumbnail-overlay-time-status-renderer,[class*="adgeShape"],[class*="badge-shape"]',e).map(x=>(x.textContent||'').trim()).find(x=>/^\d+(:\d\d)+$|^LIVE|^直播/i.test(x))||'';o.push([id,t.slice(0,160),c.split('\n')[0].slice(0,60),m.slice(0,60),d,/Sponsored|赞助|贊助/.test(T(e))?1:0,far(e)]);if(o.length>119)break}return o};
let ls='',ss='',n=0;const send=o=>{try{f5say(JSON.stringify(o))}catch(e){}};
const tick=()=>{const w=location.pathname==='/watch';document.documentElement.toggleAttribute('f5w',w);const p=P(),v=p&&$('video',p);let q={};try{q=p&&p.getVideoData?p.getVideoData():{}}catch(e){}let out=null;try{out=ytcfg.get('LOGGED_IN')===false}catch(e){}
const ad=!!(p&&p.classList.contains('ad-showing'));const er=w?$$('.ytp-error-content-wrap-reason,yt-playability-error-supported-renderers,#error-screen,yt-player-error-message-renderer').filter(e=>e.offsetWidth).map(e=>T(e).split('\n')[0]).find(x=>x)||'':'';
if(location.hostname==='m.youtube.com'&&!window.__f5d){window.__f5d=1;location.replace('https://www.youtube.com'+location.pathname+(location.search?location.search+'&':'?')+'app=desktop&persist_app=1')}const s=JSON.stringify({k:'s',u:location.pathname+location.search.replace(/[?&]app=desktop&persist_app=1/,''),out,play:!!(v&&!v.paused&&!v.ended),wait:!!(v&&!v.paused&&v.readyState<3),t:v?Math.round(v.currentTime*2)/2:0,d:v&&isFinite(v.duration)?Math.round(v.duration):0,live:!!(q.isLive),ad,id:q.video_id||'',title:q.title||'',ch:q.author||'',info:w?T($('ytd-watch-info-text #info')).replace(/\s+/g,' ').slice(0,70):'',er:er.slice(0,120),ready:document.readyState,n:w&&v&&v.paused&&v.currentTime<1?Date.now()/1500|0:0});if(s!==ss){ss=s;try{f5say(s)}catch(e){}}
if(n++%2===0){const i=list(),l=JSON.stringify(i);if(l!==ls){ls=l;send({k:'l',u:location.pathname+location.search.replace(/[?&]app=desktop&persist_app=1/,''),i})}}};
setInterval(tick,500);window.f5again=()=>{ls='';ss=''};
window.f5go=u=>{const a=$$('a[href]').find(a=>{const h=a.getAttribute('href');return h===u||(u.startsWith('/watch')&&h.startsWith(u+'&'))||(u.startsWith('/watch')&&h===u)});if(a)a.click();else location.href=u};
window.f5box=(h,f)=>{const r=document.documentElement.style;r.setProperty('--f5h',h+'px');r.setProperty('--f5f',f);dispatchEvent(new Event('resize'))};
window.f5do=(c,x)=>{const p=P(),v=p&&$('video',p);if(!p)return;if(c==='start')v&&v.paused&&p.playVideo();else if(c==='play')v&&v.paused?p.playVideo():p.pauseVideo();else if(c==='pause')p.pauseVideo();else if(c==='seek')p.seekTo(x,true);else if(c==='by')p.seekTo(Math.max(0,p.getCurrentTime()+x),true)};
window.f5more=()=>scrollTo(0,document.documentElement.scrollHeight)})()"#;

#[derive(Clone, PartialEq, Default)] pub struct Item { id: String, t: String, ch: String, m: String, d: String, ad: bool, far: u32 }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum View { Home, Subs, Grid, Find, Mine }
type Pic = (usize, usize, Vec<u32>);
/// the shelves: his own ones first, then subjects. NEXT_ = Up Next, FOUND = search results
const SHELF: [(&str, &str); NS] = [
    ("History", "/feed/history"),
    ("For you", "/"),
    ("Subscriptions", "/feed/subscriptions"),
    ("Watch later", "/playlist?list=WL"),
    ("Liked videos", "/playlist?list=LL"),
    ("English", "/results?search_query=easy+english+stories+for+beginners"),
    ("Short films", "/results?search_query=award+winning+animated+short+film"),
    ("Nature", "/results?search_query=nature+documentary+4k"),
];
/// Home category filter chips: (label, shelf index)
const CHIPS: [(&str, usize); 8] = [
    ("All", 1), ("History", 0), ("Subscriptions", 2), ("English", 5),
    ("Short films", 6), ("Nature", 7), ("Watch later", 3), ("Liked", 4),
];
const NS: usize = 8; const MINE: usize = 5; const NEXT_: usize = NS; const FOUND: usize = NS + 1;
/// card thumbnail sizes: 0 = full-width Home/Subs feed card (656x369, exact 16:9), 1 = compact search/list row (256x144),
/// 2 = player poster (VW x FH), 3 = horizontal strip/drawer card (232x130)
const SIZE: [(f32, f32); 4] = [(656., 369.), (256., 144.), (0., 0.), (232., 130.)];
const FEED_X: f32 = 46.; const FEED_STEP: f32 = 468.; const TILE: f32 = 158.; const DSTEP: f32 = 248.;
const HEAD_H: f32 = 88.; const HOME_TOP: f32 = 138.; const SUB_TOP: f32 = 96.;
const DOCK: f32 = 602.; const MINI_Y: f32 = 520.;
const LX: f32 = 28.; const LW: f32 = 692.;

#[derive(Clone, Copy, PartialEq)] enum Draw { None, Next, Speed }
pub struct App {
    pub scr: View, up: View, src: usize, now: usize, chip: usize, cx: f32, cv: f32,
    lists: HashMap<usize, Vec<Item>>, fresh: HashSet<usize>, queue: Vec<usize>, sent: Instant, u: String,
    y: HashMap<u8, f32>, v: f32, sx: HashMap<usize, f32>, sv: (usize, f32),
    pub id: String, pub title: String, pub ch: String, info: String, er: String,
    pub play: bool, wait: bool, pub ad: bool, live: bool, end: bool, t: f32, d: f32, pub cur: bool, drag: Option<f32>,
    pub full: bool, ctl: Option<Instant>, rate: f32, slow: bool, len: f32, raw: bool,
    seeked: Option<Instant>, full_at: Option<Instant>, veil: Option<Instant>, calm: Option<Instant>, gap: Option<Instant>,
    glide: bool, pub warm: bool, sec: u32,
    pub film: bool, e: f32, et: f32, from: [f32; 4], dr: f32, drt: f32, what: Draw, pulled: bool,
    q: String, field: bool, asked: String, past: Vec<String>,
    pics: HashMap<String, Option<Pic>>, want: HashSet<String>, tx: mpsc::Sender<Vec<String>>, rx: mpsc::Receiver<(String, Option<Pic>)>,
    cards: HashMap<String, (bool, Pic)>, ordered: HashSet<String>,
    sugs: Vec<String>, sugq: String, sugl: String, sugt: Instant, sug: Option<mpsc::Receiver<(String, Vec<String>)>>,
    ctx: mpsc::Sender<Ask>, crx: mpsc::Receiver<(String, bool, Pic)>,
    base: Vec<u32>, over: Vec<u32>, pick_from: Option<(usize, usize)>, blank: bool, redo: bool, over_: bool, show: bool,
    pub down: bool, way: u8, x0: f32, y0: f32, fy: f32, hist: Vec<(f32, f32, Instant)>, press: String,
    hits: Vec<(f32, f32, f32, f32, String)>, pub out: bool, tap: Option<(Instant, f32)>,
    loading: Instant, more: Instant, flash: Option<(Instant, bool)>, pub at: Instant, hung: bool, pub lost: bool, pub gone: bool,
}

fn enc(q: &str) -> String { q.bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else if b == b' ' { "+".into() } else { format!("%{b:02X}") }).collect() }
fn same(a: &str, b: &str) -> bool { a == b || (a.starts_with("/results") && a.split("search_query=").nth(1).map(|q| q.split('&').next()) == b.split("search_query=").nth(1).map(|q| q.split('&').next())) }
fn clock(t: f32) -> String { let t = t.max(0.) as u64; if t >= 3600 { format!("{}:{:02}:{:02}", t / 3600, t / 60 % 60, t % 60) } else { format!("{}:{:02}", t / 60, t % 60) } }
fn ease(t: f32) -> f32 { let t = t.clamp(0., 1.); t * t * (3. - 2. * t) }
fn avatar_color(ch: &str) -> u32 { let h = ch.bytes().fold(5381usize, |a, b| a.wrapping_mul(33).wrapping_add(b as usize)); AVATARS[h % AVATARS.len()] }
fn avatar_char(ch: &str) -> String { ch.chars().find(|c| c.is_alphanumeric() || *c > '\u{2e7f}').map(|c| c.to_uppercase().to_string()).unwrap_or_else(|| "Y".into()) }
fn draw_avatar(g: &mut Gfx, ch: &str, cx: f32, cy: f32, r: f32) {
    g.disc(cx, cy, r, hex(avatar_color(ch)));
    g.text(&avatar_char(ch), cx, cy + r * 0.36, r * 1.02, 700, WHITE, A::M, r * 1.8);
}
fn draw_yt_logo(g: &mut Gfx, x: f32, y: f32) {
    g.rr(x, y, 44., 31., 9., hex(YT_RED));
    g.icon(PLAY, x + 23., y + 15.5, 20., WHITE);
    g.text("YouTube", x + 53., y + 26.5, 31., 800, WHITE, A::L, 240.);
}
fn meta_line(i: &Item) -> String {
    if i.ad { if i.ch.is_empty() { "Sponsored".into() } else { format!("Sponsored · {}", i.ch) } }
    else if !i.ch.is_empty() && !i.m.is_empty() { format!("{} · {}", i.ch, i.m.replace("  ·  ", " · ")) }
    else if !i.ch.is_empty() { i.ch.clone() }
    else { i.m.replace("  ·  ", " · ") }
}

/// thumbnail fetcher: "size|video_id", cached in dir/pics (max 500 files). Sizes 0 and 2 use HD hq720 with mqdefault fallback.
fn pictures(dir: String, k: f32, rx: mpsc::Receiver<Vec<String>>, tx: mpsc::Sender<(String, Option<Pic>)>) {
    let d = format!("{dir}/pics"); let _ = std::fs::create_dir_all(&d);
    if let Ok(r) = std::fs::read_dir(&d) { let mut v: Vec<_> = r.flatten().filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path()))).collect(); if v.len() > 500 { v.sort(); for q in &v[..v.len() - 400] { let _ = std::fs::remove_file(&q.1); } } }
    let big = |q: &str| q.starts_with(['0', '2']);
    let file = |q: &str| { let id = q.split_once('|').map_or(q, |p| p.1); if big(q) { format!("{d}/{id}.big.jpg") } else { format!("{d}/{id}.jpg") } };
    let done = |q: &str| -> bool {
        let s = q.as_bytes()[0].saturating_sub(b'0') as usize;
        let (w, h) = if s == 2 { (VW, FH) } else { let z = SIZE[s.min(3)]; ((z.0 * k).round() as usize, (z.1 * k).round() as usize) };
        let r = if s == 2 { 0. } else if s == 0 { 16. * k } else { 12. * k };
        let Ok(b) = std::fs::read(file(q)) else { return false };
        let Some(p) = small(&b, w, h, r) else { let _ = std::fs::remove_file(file(q)); return false };
        let _ = tx.send((q.into(), Some((w, h, p)))); true
    };
    while let Ok(mut ids) = rx.recv() {
        while let Ok(q) = rx.try_recv() { ids.extend(q) }
        let miss = std::sync::Mutex::new(HashSet::new()); crate::par::many(&ids, |i| if !done(i) { miss.lock().unwrap().insert(i.clone()); });
        let miss = miss.into_inner().unwrap(); let left: Vec<String> = ids.into_iter().filter(|i| miss.contains(i)).collect();
        for c in left.chunks(8) {
            let way = std::fs::read_to_string(format!("{dir}/way")).unwrap_or_default();
            let get = |v: &[(String, String)]| { if v.is_empty() { return } let mut a = Command::new("curl"); a.args(["-4", "-s", "-f", "-Z", "--parallel-max", "8", "-m", "20"]); if !way.is_empty() { a.args(["-x", &way]); } for (f, u) in v { a.args(["-o", f, u]); } let _ = a.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status(); };
            let url = |q: &str, hi: bool| format!("https://i.ytimg.com/vi/{}/{}.jpg", q.split_once('|').map_or(q, |p| p.1), if hi { "hq720" } else { "mqdefault" });
            get(&c.iter().map(|q| (file(q), url(q, big(q)))).collect::<Vec<_>>());
            get(&c.iter().filter(|q| big(q) && !std::path::Path::new(&file(q)).exists()).map(|q| (file(q), url(q, false))).collect::<Vec<_>>());
            crate::par::many(c, |i| if !done(i) { let _ = tx.send((i.clone(), None)); });
        }
    }
}

/// decode & downsample JPEG with rounded corners
fn small(b: &[u8], w: usize, h: usize, r: f32) -> Option<Vec<u32>> {
    if w == 0 || h == 0 { return None }
    let mut d = jpeg_decoder::Decoder::new(b); let p = d.decode().ok()?; let i = d.info()?;
    if i.pixel_format != jpeg_decoder::PixelFormat::RGB24 || i.width < 2 || i.height < 2 { return None }
    let (sw, sh) = (i.width as f32, i.height as f32); let (kx, ky) = (sw / w as f32, sh / h as f32);
    let n = if kx > 1.3 { 2 } else { 1 }; let l = i.width as usize; let mut o = vec![0u32; w * h];
    for y in 0..h { for x in 0..w {
        let mut c = [0f32; 3];
        for j in 0..n { for q in 0..n {
            let (fx, fy) = (((x as f32 + (q as f32 + 0.5) / n as f32) * kx - 0.5).clamp(0., sw - 1.01), ((y as f32 + (j as f32 + 0.5) / n as f32) * ky - 0.5).clamp(0., sh - 1.01));
            let (x0, y0) = (fx as usize, fy as usize); let (u, v) = (fx - x0 as f32, fy - y0 as f32);
            for (z, c) in c.iter_mut().enumerate() { let g = |x: usize, y: usize| p[(y * l + x) * 3 + z] as f32; *c += (g(x0, y0) * (1. - u) + g(x0 + 1, y0) * u) * (1. - v) + (g(x0, y0 + 1) * (1. - u) + g(x0 + 1, y0 + 1) * u) * v; }
        } }
        let m = 1. / (n * n) as f32;
        let a = if r > 0. { let (dx, dy) = ((r - x as f32 - 0.5).max(x as f32 + 0.5 - (w as f32 - r)).max(0.), (r - y as f32 - 0.5).max(y as f32 + 0.5 - (h as f32 - r)).max(0.)); (r + 0.5 - dx.hypot(dy)).clamp(0., 1.) } else { 1. };
        o[y * w + x] = (a * 255.) as u32 * 0x1000000 | ((c[2] * m * a) as u32) << 16 | ((c[1] * m * a) as u32) << 8 | (c[0] * m * a) as u32;
    } }
    Some(o)
}

/// blit a VW-wide picture into any rectangle with rounded corners
fn fit(o: &mut [u32], s: &[u32], sh: usize, r: [f32; 4], round: f32) {
    let (x0, y0, w, h) = (r[0], r[1], r[2].max(1.), r[3].max(1.));
    let q = (VW as f32 / w).min(sh as f32 / h); let (kx, ky) = (q, q);
    let (cx, cy) = ((VW as f32 - w * q) / 2., (sh as f32 - h * q) / 2.);
    let two = kx > 1.4;
    let (a, b) = (x0.max(0.) as usize, ((x0 + w) as usize).min(VW));
    let (ya, yb) = (y0.max(0.) as usize, ((y0 + h) as usize).min(PH));
    if ya >= yb || a >= b { return }
    crate::par::bands(&mut o[ya * VW..yb * VW], VW, |r0, o| for (i, o) in o.chunks_exact_mut(VW).enumerate() {
        let y = ya + r0 + i; let fy = y as f32 + 0.5 - y0;
        let e = (round - fy.min(h - fy)).max(0.);
        let cut = if round > 0. { round - (round * round - e * e).max(0.).sqrt() } else { 0. };
        let (a, b) = (((x0 + cut) as usize).max(a), ((x0 + w - cut) as usize).min(b));
        let fy = fy * ky + cy; let sy = (fy as usize).min(sh - 1); let s2 = ((fy + ky * 0.5) as usize).min(sh - 1);
        for x in a..b {
            let fx = (x as f32 + 0.5 - x0) * kx + cx; let sx = (fx as usize).min(VW - 1); let p = s[sy * VW + sx];
            o[x] = if two { let q = s[s2 * VW + ((fx + kx * 0.5) as usize).min(VW - 1)]; ((p & 0xfefefe) >> 1).wrapping_add((q & 0xfefefe) >> 1) | 0xff000000 } else { p | 0xff000000 }
        }
    });
}

const TOPICS: [&str; 8] = ["Music", "Learn English", "Movies", "News", "Technology", "Cooking", "Documentary", "Travel"];
fn proposals(way: &str, q: &str) -> Vec<String> {
    let mut c = Command::new("curl"); c.args(["-4", "-s", "-m", "14"]); if !way.is_empty() { c.args(["-x", way]); }
    let u = format!("https://suggestqueries.google.com/complete/search?client=firefox&ds=yt&oe=utf-8&q={}", enc(q));
    c.arg(u).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()
        .and_then(|o| serde_json::from_slice::<J>(&o.stdout).ok())
        .map(|j| j[1].as_array().into_iter().flatten().filter_map(|q| q.as_str().map(String::from)).take(4).collect())
        .unwrap_or_default()
}

type Ask = (String, usize, Item, Option<Pic>);
/// background worker painting YouTube cards at full crispness
fn painter(k: f32, rx: std::sync::Arc<std::sync::Mutex<mpsc::Receiver<Ask>>>, tx: mpsc::Sender<(String, bool, Pic)>) {
    crate::par::fast_cores(false); let mut g = Gfx::new(); g.ff = "Manrope"; g.k = k;
    let next = || rx.lock().unwrap().recv();
    while let Ok((key, s, i, pic)) = next() {
        let g = &mut g; let z = SIZE[s]; g.clear();
        let rad = if s == 0 { 16. } else { 12. };
        g.rr(0., 0., z.0, z.1, rad, hex(YT_CHIP));
        let sub = meta_line(&i);
        if s == 0 {
            // Official YouTube full-width vertical feed card: 668x376 thumbnail + circular channel avatar + 2-line title + metadata
            draw_avatar(g, &i.ch, 21., z.1 + 36., 20.);
            let (_, h) = g.para(&i.t, 54., z.1 + 10., z.0 - 58., 23.5, 700, Some(WHITE), 2, A::L);
            g.text(&sub, 54., z.1 + 10. + h + 21., 19., 500, YT_SUB, A::L, z.0 - 58.);
        } else if s == 1 {
            // Compact YouTube row (Search & Playlist lists): 256x144 thumb left + title & channel right
            let (_, h) = g.para(&i.t, 274., 8., 424., 23.5, 700, Some(WHITE), 2, A::L);
            g.text(&i.ch, 274., 8. + h + 25., 19.5, 500, YT_SUB, A::L, 424.);
            if !i.m.is_empty() && !i.ad {
                g.text(&i.m.replace("  ·  ", " · "), 274., 8. + h + 50., 17.5, 500, YT_DIM, A::L, 424.);
            } else if i.ad {
                g.text("Sponsored", 274., 8. + h + 50., 17.5, 600, YT_DIM, A::L, 200.);
            }
        } else {
            // Compact horizontal card (History strip & Up Next drawer): 232x130 thumb + 2-line title + channel
            let (_, h) = g.para(&i.t, 2., z.1 + 6., z.0 - 4., 18.5, 650, Some(WHITE), 2, A::L);
            g.text(&i.ch, 2., z.1 + 6. + h + 18., 16., 500, YT_SUB, A::L, z.0 - 4.);
        }
        let cw = if s == 1 { 700. } else { z.0 };
        let ch = z.1 + match s { 0 => 92., 1 => 0., 3 => 62., _ => 0. };
        let (w, hh) = (((cw * k).round() as usize).min(VW), ((ch * k).round() as usize).min(H as usize));
        let cut = |g: &Gfx| { let p = blit::px(&g.p); let mut o = Vec::with_capacity(w * hh); for y in 0..hh { o.extend_from_slice(&p[y * VW..][..w]) } o };
        let mut o = cut(g);
        if let Some(p) = &pic { for y in 0..p.1.min(hh) { o[y * w..][..w.min(p.0)].copy_from_slice(&p.2[y * p.0..][..w.min(p.0)]) } }
        // Overlay duration/LIVE badge + flush red watched-progress bar on top of the thumbnail
        g.clear();
        if !i.d.is_empty() {
            let live = !i.d.starts_with(|c: char| c.is_ascii_digit());
            let bw = if live { 60. } else { 16. + i.d.len() as f32 * 10. };
            let bh = if s == 0 { 28. } else { 24. };
            let fs = if s == 0 { 18. } else { 16. };
            let pad = if s == 0 { 12. } else { 8. };
            let by = z.1 - bh - if i.far > 0 { 10. } else { 8. };
            g.rr(z.0 - pad - bw, by, bw, bh, 6., if live { hex(YT_RED) } else { C(0, 0, 0, 0.82) });
            g.text(if live { "LIVE" } else { &i.d }, z.0 - pad - bw / 2., by + bh * 0.74, fs, 700, WHITE, A::M, 90.);
        }
        if i.far > 0 {
            let bh = if s == 0 { 5. } else { 4. };
            let m = if s == 0 { 6. } else { 4. };
            let bar_w = z.0 - m * 2.;
            g.rr(m, z.1 - bh - 1., bar_w, bh, bh / 2., WHITE.a(0.32));
            g.rr(m, z.1 - bh - 1., (bar_w * (i.far as f32 / 100.).clamp(0.03, 1.)).max(bh), bh, bh / 2., hex(YT_RED));
        }
        for (d, s) in o.iter_mut().zip(cut(g)) { if s != 0 { *d = blit::over(*d, s) } }
        if tx.send((key, pic.is_some(), (w, hh, o))).is_err() { return }
    }
}

impl App {
    pub fn new(dir: &str, k: f32) -> App {
        let (tx, r) = mpsc::channel(); let (t, rx) = mpsc::channel(); let d = dir.to_string();
        std::thread::spawn(move || { crate::par::fast_cores(false); pictures(d, k, r, t) });
        let (ctx, cr) = mpsc::channel(); let (ct, crx) = mpsc::channel();
        let cr = std::sync::Arc::new(std::sync::Mutex::new(cr));
        for _ in 0..3 { let (r, t) = (cr.clone(), ct.clone()); std::thread::spawn(move || painter(k, r, t)); }
        drop(ct); let now = Instant::now();
        let past = js(&format!("{dir}/searches.json")).as_array().map(|a| a.iter().filter_map(|q| q.as_str().map(String::from)).collect()).unwrap_or_default();
        let lists = js(&format!("{dir}/shelves.json")).as_array().into_iter().flatten().enumerate().map(|(i, l)| (i, items(l))).filter(|l| !l.1.is_empty()).collect();
        App { scr: View::Home, up: View::Home, src: 1, now: 1, chip: 0, cx: 0., cv: 0., lists, fresh: HashSet::new(), queue: vec![], sent: now, u: String::new(), y: HashMap::new(), v: 0., sx: HashMap::new(), sv: (0, 0.),
            id: String::new(), title: String::new(), ch: String::new(), info: String::new(), er: String::new(),
            play: false, wait: false, ad: false, live: false, end: false, t: 0., d: 0., cur: false, drag: None,
            full: false, ctl: None, rate: 1., slow: false, len: 0., raw: false, seeked: None, full_at: None, veil: None, calm: None, gap: None, glide: false, warm: false, sec: 0,
            film: false, e: 0., et: 0., from: [0.; 4], dr: 0., drt: 0., what: Draw::None, pulled: false,
            q: String::new(), field: false, asked: String::new(), past, pics: HashMap::new(), want: HashSet::new(), tx, rx, cards: HashMap::new(), ordered: HashSet::new(),
            sugs: vec![], sugq: String::new(), sugl: String::new(), sugt: now, sug: None, ctx, crx,
            base: vec![YT_BG_PX; blit::N], over: vec![0; blit::N], pick_from: None, blank: false, redo: true, over_: true, show: false,
            down: false, way: 0, x0: 0., y0: 0., fy: 0., hist: vec![], press: String::new(), hits: vec![], out: false, tap: None,
            loading: now, more: now, flash: None, at: now, hung: false, lost: false, gone: false }
    }
    pub fn mock(&mut self) {
        let l = self.list(FOUND).to_vec();
        for s in 0..NS {
            let mut v = l.clone(); v.rotate_left((s * 5) % l.len().max(1));
            if s == 0 || s == 1 { for (n, i) in v.iter_mut().enumerate() { if s == 0 || n % 3 == 0 { i.far = 18 + (n as u32 * 23) % 76 } } }
            self.lists.insert(s, v); self.fresh.insert(s);
        }
        self.scr = View::Home; self.chip = 0; self.redo = true
    }
    pub fn demo(&mut self) {
        let now = Instant::now();
        self.cur = true; self.raw = false; self.ad = false; self.play = true;
        self.t = 124.; self.d = 392.; self.full_at = Some(now - Duration::from_secs(2));
        self.over_ = true; self.redo = true;
    }
    pub fn redo_all(&mut self) { self.redo = true; self.over_ = true }
    pub fn type_(&mut self, t: &str) { self.redo = true; if self.q.chars().count() < 80 { self.q.push_str(t) } }
    pub fn rub(&mut self) { self.redo = true; self.q.pop(); }
    pub fn put(&mut self, t: &str) { self.q = t.into(); self.scr = View::Find }
    pub fn big(&self) -> bool { self.film && self.et == 1. }
    pub fn mark(&self) -> (View, usize, bool, String, String) { (self.scr, self.src, self.big(), self.asked.clone(), self.id.clone()) }
    fn path(&self, s: usize) -> String { if s == FOUND { if self.asked.is_empty() { String::new() } else { format!("/results?search_query={}", enc(&self.asked)) } } else { SHELF.get(s).map_or(String::new(), |s| s.1.into()) } }
    fn list(&self, s: usize) -> &[Item] { self.lists.get(&s).map_or(&[], |v| v) }
    fn home_shelf(&self) -> usize {
        let want = CHIPS.get(self.chip).map_or(1, |c| c.1);
        if self.chip == 0 && self.list(1).is_empty() {
            [0usize, 2, 5, 6, 7].into_iter().find(|s| !self.list(*s).is_empty()).unwrap_or(1)
        } else { want }
    }
    fn now_(&self) -> usize { match self.scr { View::Home => self.home_shelf(), View::Subs => 2, View::Find => FOUND, View::Grid => self.src, View::Mine => 0 } }
    fn key(&self) -> u8 { match self.scr { View::Home => 20 + self.chip as u8, View::Subs => 2, View::Grid => 30 + self.src as u8, View::Find => 9, View::Mine => 10 } }
    fn pos(&self) -> f32 { self.y.get(&self.key()).copied().unwrap_or(0.) }
    fn set(&mut self, y: f32) { let k = self.key(); self.y.insert(k, y); self.redo = true }
    fn is_feed(&self) -> bool { matches!(self.scr, View::Home | View::Subs) }
    fn chip_max(&self) -> f32 { let mut w = 24f32; for (l, _) in CHIPS { w += l.chars().count() as f32 * 13.5 + 40. + 10.; } (w + 16. - 748.).max(0.) }
    fn max(&self) -> f32 {
        let foot = if self.film { 184. } else { 112. };
        let h = match self.scr {
            View::Home => HOME_TOP + self.list(self.home_shelf()).len() as f32 * FEED_STEP,
            View::Subs => SUB_TOP + self.list(2).len() as f32 * FEED_STEP,
            View::Mine => SUB_TOP + 276. + 2. * 100. + 24.,
            View::Grid | View::Find => SUB_TOP + self.list(self.now_()).len() as f32 * TILE,
        };
        (h + foot - 700.).max(0.)
    }
    fn smax(&self, s: usize) -> f32 { (self.list(s).len() as f32 * DSTEP + 24. - 748.).max(0.) }
    pub fn moving(&self) -> bool { !self.down && (self.v != 0. || self.sv.1 != 0. || self.cv != 0. || self.glide || self.pos() < 0. || self.pos() > self.max()) || self.film && (self.e != self.et || self.dr != self.drt) && !self.pulled }
    pub fn found(&self) -> String { self.path(FOUND) }
    pub fn runs(&self) -> bool { self.film && (self.raw || self.full_at.is_some_and(|f| f.elapsed().as_millis() > 450)) }
    fn shown(&self) -> bool { self.big() && self.e > 0.98 && self.dr < 0.05 && self.drt == 0. && !self.ad && !self.raw && self.cur && (self.drag.is_some() || self.ctl.is_some_and(|c| c.elapsed().as_millis() < 3600) || self.cur && !self.play && !self.wait && self.d > 0.) }
    /// Official YouTube Watch Page: top-anchored 16:9 player [0, 0, 748, 421], or fullscreen fill [0, 0, 748, 666]
    fn stage(&self) -> [f32; 4] { if self.full && self.dr == 0. { [0., 0., VW as f32, FREE as f32] } else { [0., 0., VW as f32, FH as f32] } }
    fn rect(&self) -> [f32; 4] { let (a, b) = (self.from, self.stage()); let e = self.e; [0, 1, 2, 3].map(|i| a[i] + (b[i] - a[i]) * e) }
    fn pick(&self, id: &str) -> Option<(usize, usize, Item)> { let (s, n) = id.strip_prefix('c')?.split_once('.')?; let (s, n) = (s.parse().ok()?, n.parse().ok()?); Some((s, n, self.list(s).get(n)?.clone())) }
    fn keep(&self, dir: &str) {
        let v: Vec<J> = (0..NS).map(|s| J::Array(self.list(s).iter().take(24).map(|i| json!([i.id, i.t, i.ch, i.m, i.d, i.ad as u8, i.far])).collect())).collect();
        let tmp = format!("{dir}/shelves.json.t");
        if std::fs::write(&tmp, J::Array(v).to_string()).is_ok() { let _ = std::fs::rename(&tmp, format!("{dir}/shelves.json")); }
    }
    pub fn stat(&self) -> J {
        json!({"q": self.q, "sugs": self.sugs.len(), "view": format!("{:?}", self.scr), "chip": self.chip, "n": self.list(self.now_()).len(),
            "shelves": (0..10).map(|s| self.list(s).len()).collect::<Vec<_>>(), "fresh": self.fresh.len(), "u": self.u.split('?').next(),
            "id": self.id, "title": self.title, "play": self.play, "t": self.t, "d": self.d, "ad": self.ad, "full": self.full, "er": self.er,
            "pics": self.pics.values().filter(|p| p.is_some()).count(), "ctl": self.shown(), "y": self.pos(), "moving": self.moving(),
            "film": self.film, "big": self.big(), "e": self.e, "dr": self.dr, "cur": self.cur, "end": self.end, "rate": self.rate, "raw": self.raw, "fs": self.full_at.is_some()})
    }
}

fn items(l: &J) -> Vec<Item> {
    l.as_array().into_iter().flatten().map(|q| {
        let g = |i: usize| q[i].as_str().unwrap_or("").to_string();
        Item { id: g(0), t: g(1).split_whitespace().collect::<Vec<_>>().join(" "), ch: g(2), m: g(3), d: g(4), ad: q[5] == 1, far: q[6].as_u64().unwrap_or(0) as u32 }
    }).collect()
}

impl Web {
    pub fn page(&mut self, p: J) {
        let s = |k: &str| p[k].as_str().unwrap_or("").to_string(); let a = &mut self.a;
        if p["k"] == "l" {
            let v = items(&p["i"]); let u = s("u"); if v.is_empty() || u.starts_with("/watch") { return }
            let Some(k) = (0..NS).chain([FOUND]).find(|k| same(&a.path(*k), &u)) else { return };
            if a.fresh.insert(k) && k < NS {
                if a.queue.is_empty() && k == 1 {
                    let f = format!("{}/subjects", self.dir);
                    let old = std::fs::metadata(&f).ok().and_then(|m| m.modified().ok()).and_then(|m| m.elapsed().ok()).is_none_or(|e| e.as_secs() > 72000);
                    if old { let _ = std::fs::write(f, ""); }
                    a.queue = (MINE..NS).rev().filter(|k| old || a.list(*k).is_empty()).chain([4, 3, 2, 0]).collect(); a.now = 1
                }
            }
            if a.list(k) != v { a.lists.insert(k, v); a.redo = true; self.dirty = true; if k < NS { let d = self.dir.clone(); self.a.keep(&d) } }
            return
        }
        if p["k"] != "s" { return }
        a.u = s("u");
        if p["ready"] != "loading" {
            if let Some(b) = self.begun.take() {
                self.took = b.elapsed().as_secs_f32();
                let f = format!("{}/way", self.dir); let w = std::fs::read_to_string(&f).unwrap_or_else(|_| PROXY.into()); let _ = std::fs::write(f, w);
                self.a.redo = true; self.dirty = true;
                let b = std::mem::take(&mut self.back); if let Some(u) = b.strip_prefix(WWW) { self.go(u) }
            }
            if self.a.lost || !self.note.is_empty() { self.a.lost = false; self.a.redo = true; self.note.clear(); self.dirty = true }
        }
        if self.guest { return }
        if p["out"] == true && !self.skip { return self.sign() }
        if p["out"].is_boolean() && self.a.out != (p["out"] == true) { self.a.out = p["out"] == true; self.a.redo = true; self.dirty = true }
    }
    fn news_film(&mut self, n: film::Now) {
        let a = &mut self.a; if !a.film { return } let now = Instant::now();
        if n.play && n.t > 0.05 && !a.cur { a.cur = true; a.raw = false; self.dirty = true }
        if a.cur && a.full_at.is_none() && !self.listen && a.calm.is_none_or(|c| c <= now) {
            a.calm = None; if let Some(k) = self.m.as_ref().and_then(|m| m.keys.as_ref()) { k.press('f' as u64) }
            a.full_at = Some(now); a.veil = Some(now + Duration::from_millis(6000))
        }
        let ad = a.cur && a.len > 0. && n.d > 0. && (n.d - a.len).abs() > 2.5 && (n.title.is_empty() || n.title == a.title || n.d < 190.);
        if ad != a.ad { a.ad = ad; a.over_ = true; self.dirty = true }
        if !a.cur { return }
        if n.d == 0. && !n.play && n.title.is_empty() && a.seeked.is_none() && !a.end {
            let since = *a.gap.get_or_insert(now);
            if a.er.is_empty() && a.d > 0. && since.elapsed().as_secs() >= 6 {
                a.er = "YouTube stopped this video.".into(); a.play = false; self.play = false; a.over_ = true; a.redo = true; self.dirty = true
            }
            return
        }
        a.gap = None;
        if n.play && !a.er.is_empty() { a.er.clear(); a.over_ = true; self.dirty = true }
        if n.play != a.play && a.seeked.is_none() { a.play = n.play; a.over_ = true; a.redo = true; self.dirty = true }
        if a.seeked.is_some_and(|s| s <= now) { a.seeked = None }
        if !ad && n.d > 0. {
            a.d = n.d;
            if a.seeked.is_none() && a.drag.is_none() { a.t = n.t; if n.rate > 0.1 { a.rate = n.rate; a.slow = false } else { a.slow = true } }
            if !n.title.is_empty() && n.title != a.title {
                if !a.title.is_empty() && a.len > 0. && (n.d - a.len).abs() > 2.5 { a.id.clear(); a.len = 0. }
                a.title = n.title; a.ch = n.ch; a.redo = true; a.over_ = true; self.dirty = true
            }
        }
        let end = !ad && !a.play && a.d > 5. && a.t > a.d - 1.5;
        if end && !a.end && a.big() { a.what = Draw::Next; a.drt = 1.; a.over_ = true; self.dirty = true }
        a.end = end; self.play = a.play;
    }
    fn hear(&mut self, now: Instant) {
        if let Some(rx) = &self.mrx { match rx.try_recv() { Ok(b) => { self.m = b.0; self.mrx = None; self.a.loading = now } Err(mpsc::TryRecvError::Disconnected) => self.mrx = None, _ => {} } }
        let v: Vec<film::Now> = self.m.as_ref().map(|m| m.rx.try_iter().collect()).unwrap_or_default();
        for n in v { self.news_film(n) }
        if self.m.as_mut().is_some_and(|m| !m.alive()) { self.end_film() }
    }
    pub fn playing(&self) -> bool { self.mode == Mode::App && self.a.film && (self.a.play || self.mrx.is_some() || self.m.is_some() && !self.a.cur && self.a.loading.elapsed().as_secs() < 40) }
    /// twice a second while in background or dark screen: audio continues, auto-advances Up Next, rests after 60s silence
    pub fn night(&mut self) {
        let now = Instant::now(); self.sound(); self.hear(now);
        if self.a.cur && let Some(m) = &mut self.m { m.away(true) }
        if self.playing() { self.quiet = None; return }
        let q = self.quiet.get_or_insert(now).elapsed().as_secs();
        if self.a.end && q > 8 && !self.a.list(NEXT_).is_empty() { self.quiet = None; self.act("skip"); return }
        if q > 60 || !self.a.film {
            self.listen = false; self.stop(); std::thread::sleep(Duration::from_millis(160));
            if let Some(m) = &self.m { m.freeze(true) }
            if let Some(s) = &mut self.snd { s.rest() }
        }
    }
    pub fn light(&mut self) {
        self.listen = false; self.darken = false;
        if let Some(m) = &mut self.m {
            if m.gone { m.freeze(false); m.away(false); self.a.full_at = None; self.a.calm = Some(Instant::now() + Duration::from_millis(450)) }
        }
    }
    fn tell(&mut self, d: Do) { if let Some(m) = &self.m { m.say(d) } }
    pub fn stop(&mut self) { if self.play || self.a.play { self.a.play = false; self.play = false; self.a.seeked = Some(Instant::now() + Duration::from_millis(900)); self.tell(Do::Pause); self.a.over_ = true; self.a.redo = true; self.dirty = true } }
    fn jump(&mut self, t: f32) { let a = &mut self.a; let t = t.clamp(0., (a.d - 0.5).max(0.)); a.t = t; a.end = false; a.seeked = Some(Instant::now() + Duration::from_millis(1100)); a.over_ = true; self.dirty = true; self.tell(Do::Set(t)) }
    fn letter(&mut self, c: char, n: usize) { if let Some(k) = self.m.as_ref().and_then(|m| m.keys.as_ref()) { for _ in 0..n { k.press(c as u64) } } self.a.veil = Some(Instant::now() + Duration::from_millis(3600)); self.dirty = true }
    pub fn end_film(&mut self) { self.mrx = None; self.m = None; self.play = false; if let Some(s) = &mut self.snd { s.to(To::Rest) } let a = &mut self.a; a.film = false; a.e = 0.; a.et = 0.; a.play = false; a.cur = false; a.id.clear(); a.redo = true; self.dirty = true }
    pub fn go(&mut self, u: &str) {
        if u.is_empty() { return }
        if self.c.is_none() || self.guest {
            if u.starts_with("/results") {
                self.a.loading = Instant::now();
                if self.c.is_none() {
                    let busy = self.m.is_some() || self.mrx.is_some();
                    if busy || !self.skip && !signed(&self.dir) { return self.open_guest(&format!("{WWW}{u}")) }
                    self.back = format!("{WWW}{u}"); let (d, a) = (self.dir.clone(), self.ao.clone()); return self.open(&d, &a)
                }
            } else { return }
        }
        self.a.sent = Instant::now(); self.a.loading = Instant::now();
        if self.begun.is_some() { self.back = format!("{WWW}{u}"); return }
        let qu = serde_json::to_string(u).unwrap_or_else(|_| "\"/\"".into());
        let qw = serde_json::to_string(&format!("{WWW}{u}")).unwrap_or_else(|_| "\"https://www.youtube.com/\"".into());
        self.run(&format!("window.f5go?f5go({qu}):location.href={qw}"));
    }
    fn send(&mut self) { self.send_at(0.) }
    fn send_at(&mut self, t: f32) {
        let u = format!("{WWW}/watch?v={}{}", self.a.id, if t > 3. { format!("&t={}s", t as u32) } else { String::new() });
        let ao = self.sink(); let p = known(&self.dir).unwrap_or_else(|| PROXY.into());
        self.mrx = None; let c = if self.guest { None } else { self.begun = None; self.c.take() };
        self.mrx = Some(film::load(self.dir.clone(), p, ao, u, (self.m.take(), c)))
    }
    fn film(&mut self, i: Item, from: [f32; 4]) {
        self.keys(false);
        let after = {
            let s = self.a.pick_from.take(); let mut v: Vec<Item> = vec![];
            if let Some((s, n)) = s { v.extend(self.a.list(s).iter().skip(n + 1).cloned()); if s != NEXT_ { v.extend(self.a.list(s).iter().take(n).cloned()) } }
            v.extend(self.a.list(1).iter().cloned());
            let mut seen = HashSet::new(); v.retain(|q| q.id != i.id && seen.insert(q.id.clone())); v.truncate(40); v
        };
        self.a.lists.insert(NEXT_, after);
        let a = &mut self.a; a.field = false;
        if !(a.film && a.id == i.id && a.er.is_empty()) {
            let was = a.film && a.big(); a.fill(i); a.film = true;
            if !was { a.from = from; a.e = 0. }
            self.play = false; self.pic.fill(0xff000000); self.send()
        } else if !a.play {
            a.play = true; a.seeked = Some(Instant::now() + Duration::from_millis(900)); self.play = true; self.tell(Do::Play)
        }
        let a = &mut self.a; a.et = 1.; a.drt = 0.; a.v = 0.; a.redo = true; a.over_ = true; self.dirty = true
    }
    pub fn open_id(&mut self, id: &str) { self.film(Item { id: id.into(), ..Default::default() }, [24., 162., 700., 394.]) }
    fn shrink(&mut self) { let m = self.mini(); let a = &mut self.a; a.from = m; a.et = 0.; a.drt = 0.; a.ctl = None; a.redo = true; a.full = false; self.dirty = true }
    fn mini(&self) -> [f32; 4] { let (k, x, y) = (self.g.k, self.g.ox, self.g.oy); [12. * k + x, (MINI_Y + 5.) * k + y, 128. * k, 72. * k] }
    fn close_film(&mut self) { let o = self.m.take(); self.end_film(); film::gone(o) }
    pub fn seek(&mut self) {
        let q = self.a.q.trim().to_string(); self.keys(false); self.a.field = false; self.a.redo = true;
        if q.is_empty() { return }
        let a = &mut self.a; a.asked = q.clone(); a.past.retain(|p| *p != q); a.past.insert(0, q); a.past.truncate(8);
        let tmp = format!("{}/searches.json.t", self.dir);
        if std::fs::write(&tmp, json!(a.past).to_string()).is_ok() { let _ = std::fs::rename(&tmp, format!("{}/searches.json", self.dir)); }
        a.lists.remove(&FOUND); a.y.insert(9, 0.); a.scr = View::Find;
        let p = a.path(FOUND); self.go(&p); self.dirty = true
    }
    pub fn app_back(&mut self) -> bool {
        self.dirty = true; self.a.redo = true; let a = &mut self.a;
        if a.big() { if a.drt > 0. { a.drt = 0.; return true } if a.full { a.full = false; a.over_ = true; return true } self.shrink(); return true }
        if self.kb { self.keys(false); self.a.field = false; if self.a.asked.is_empty() { self.a.scr = View::Home } return true }
        if self.a.scr != View::Home {
            self.a.scr = if self.a.scr == View::Grid && self.a.up == View::Mine { View::Mine } else { View::Home };
            self.a.v = 0.; return true
        }
        false
    }
    pub fn act(&mut self, t: &str) -> bool {
        self.dirty = true; self.a.redo = true; self.a.over_ = true; let now = Instant::now();
        if let Some((s, n, i)) = self.a.pick(t) { let r = self.spot(s, n); self.a.pick_from = Some((s, n)); self.film(i, r); return true }
        let n: usize = t.trim_start_matches(|c: char| !c.is_ascii_digit()).parse().unwrap_or(0);
        match t.trim_end_matches(|c: char| c.is_ascii_digit()) {
            "back" => return self.app_back(),
            "chip" if n < CHIPS.len() => {
                self.a.chip = n; self.a.v = 0.; let k = self.a.key(); self.a.y.insert(k, 0.);
                let s = CHIPS[n].1;
                if self.a.list(s).is_empty() || !self.a.fresh.contains(&s) { let p = self.a.path(s); if !same(&self.a.u, &p) { self.a.now = s; self.go(&p) } }
            }
            "shelf" => {
                self.a.up = self.a.scr; self.a.src = n; self.a.scr = View::Grid; self.a.v = 0.;
                let k = self.a.key(); self.a.y.insert(k, 0.);
                let p = self.a.path(n); if !same(&self.a.u, &p) { self.go(&p) }
            }
            "home" => { if self.a.scr == View::Home { let k = self.a.key(); self.a.y.insert(k, 0.); } self.a.scr = View::Home; self.a.v = 0. }
            "subs" => {
                if self.a.scr == View::Subs { self.a.y.insert(2, 0.); }
                self.a.scr = View::Subs; self.a.v = 0.;
                if !self.a.fresh.contains(&2) { let p = self.a.path(2); if !same(&self.a.u, &p) { self.a.now = 2; self.go(&p) } }
            }
            "mine" => { self.a.scr = View::Mine; self.a.v = 0. }
            "look" => { self.a.scr = View::Find; self.a.v = 0.; if self.a.asked.is_empty() { self.a.field = true; self.loc.send = "Search"; self.keys(true) } }
            "typed" => self.seek(),
            "sug" => if let Some(q) = self.a.sugs.get(n).cloned() { self.a.q = q; self.seek() },
            "topic" => if let Some(q) = TOPICS.get(n) { self.a.q = q.to_string(); self.seek() },
            "find" => { self.a.scr = View::Find; self.a.v = 0.; self.a.field = true; self.loc.send = "Search"; self.keys(true) }
            "clear" => { self.a.q.clear(); self.a.field = true; self.loc.send = "Search"; self.keys(true) }
            "past" => if let Some(q) = self.a.past.get(n).cloned() { self.a.q = q; self.seek() },
            "big" => { let m = self.mini(); let a = &mut self.a; a.from = m; a.et = 1.; a.ctl = Some(now) }
            "shut" => self.close_film(),
            "play" => {
                self.a.ctl = Some(now); self.a.play = !self.a.play; self.play = self.a.play;
                self.a.seeked = Some(now + Duration::from_millis(900));
                if self.a.play && self.a.end { self.jump(0.) }
                let p = self.a.play; self.tell(if p { Do::Play } else { Do::Pause })
            }
            "less" | "plus" => { self.a.ctl = Some(now); let q = self.a.t + if t == "less" { -10. } else { 10. }; self.jump(q) }
            "fill" => { self.a.full = !self.a.full; self.a.drt = 0.; self.a.ctl = Some(now) }
            "cc" => { self.a.ctl = Some(now); self.letter('c', 1); let f = format!("{}/letters", self.dir); if !std::path::Path::new(&f).exists() { self.letter('+', 2); let _ = std::fs::write(f, ""); } }
            "speed" => self.open_drawer(Draw::Speed),
            "next" => self.open_drawer(Draw::Next),
            "close_dr" => { self.a.drt = 0.; }
            "skip" => if let Some(i) = self.a.list(NEXT_).first().cloned() { self.a.pick_from = Some((NEXT_, 0)); self.film(i, [0., 0., VW as f32, FH as f32]) },
            "o" => { let q = RATES[n.min(5)]; let d = ((q - self.a.rate) / 0.25).round(); self.a.rate = q; self.a.seeked = Some(now + Duration::from_millis(1100)); self.letter(if d > 0. { '>' } else { '<' }, d.abs() as usize); self.a.drt = 0.; }
            "load" if self.a.id.is_empty() => { self.act("skip"); }
            "load" => { let t = self.a.t; let (ti, ch, l) = (self.a.title.clone(), self.a.ch.clone(), self.a.len); let a = &mut self.a; a.er.clear(); a.gap = None; a.cur = false; a.raw = false; a.full_at = None; a.loading = now; a.title = ti; a.ch = ch; a.len = l; self.send_at(t) }
            "sign" => { self.skip = false; self.sign() }
            "again" => { let p = self.a.path(self.a.now_()); if self.c.is_none() && self.m.is_none() && self.mrx.is_none() { let (d, a) = (self.dir.clone(), self.ao.clone()); self.open(&d, &a) } else { self.go(&p) } }
            _ => {}
        }
        true
    }
    fn open_drawer(&mut self, d: Draw) { self.a.full = false; self.a.what = d; self.a.drt = 1.; self.a.ctl = None }
    fn spot(&self, s: usize, n: usize) -> [f32; 4] {
        let (k, ox, oy) = (self.g.k, self.g.ox, self.g.oy); let a = &self.a;
        let (x, y, z) = if a.is_feed() {
            let base = if a.scr == View::Home { HOME_TOP } else { SUB_TOP };
            (FEED_X, base + n as f32 * FEED_STEP - a.pos(), SIZE[0])
        } else if a.scr == View::Mine {
            let sx = a.sx.get(&s).copied().unwrap_or(0.);
            (24. + n as f32 * DSTEP - sx, SUB_TOP + 46. - a.pos(), SIZE[3])
        } else {
            (24., SUB_TOP + n as f32 * TILE - a.pos(), SIZE[1])
        };
        [x * k + ox, y * k + oy, z.0 * k, z.1 * k]
    }
    pub fn finger(&mut self, k: u8, x: f32, y: f32) {
        let now = Instant::now(); let (gx, gy) = ((x - self.g.ox) / self.g.k, (y - self.g.oy) / self.g.k);
        self.dirty = true; let big = self.a.big(); let mini = self.a.film && !big; let gk = self.g.k;
        let a = &mut self.a; a.over_ = true;
        match k {
            0 => {
                a.down = true; let fast = a.v.abs() > 60. || a.sv.1.abs() > 60. || a.cv.abs() > 60.;
                a.way = if fast { 9 } else { 0 }; a.v = 0.; a.sv.1 = 0.; a.cv = 0.;
                a.x0 = x; a.y0 = y; a.fy = a.pos(); a.hist = vec![(x, y, now)]; a.redo = true;
                a.press = a.hits.iter().rev().find(|h| gx >= h.0 && gx < h.0 + h.2 && gy >= h.1 && gy < h.1 + h.3).map(|h| h.4.clone()).unwrap_or_default();
                if a.press == "line" && a.d > 0. { a.way = 5; a.drag = Some((gx - LX).clamp(0., LW) / LW * a.d) }
                else if fast { a.press.clear() }
            }
            1 if a.down => {
                a.hist.push((x, y, now)); if a.hist.len() > 10 { a.hist.remove(0); } let (dx, dy) = (x - a.x0, y - a.y0);
                if a.way == 0 && dx.hypot(dy) > 15. {
                    let side = dx.abs() > dy.abs();
                    let gy0 = (a.y0 - self.g.oy) / gk;
                    a.way = if a.y0 > 668. && !side && dy < 0. { 4 } // bottom gesture bar always pushes app to background (keeps audio playing!)
                        else if big {
                            if a.dr > 0.5 {
                                if side && a.what == Draw::Next && a.y0 > FH as f32 { a.sv = (NEXT_, 0.); a.fy = a.sx.get(&NEXT_).copied().unwrap_or(0.); 7 }
                                else if side { 3 } else { 11 }
                            } else if a.ad && !side && dy < 0. { 3 }
                            else if side && a.y0 < FH as f32 + if a.full { 245. } else { 0. } { if a.d > 0. && !a.live { a.fy = a.t; 10 } else { 3 } }
                            else if side { 3 }
                            else if dy < 0. { 12 }
                            else { 6 }
                        } else if mini && a.press == "big" { if side { 3 } else if dy < 0. { 13 } else { 14 } }
                        else if side {
                            if a.x0 < 34. && dx > 0. && a.scr != View::Home { 2 }
                            else if a.scr == View::Home && (92. ..160.).contains(&gy0) { a.fy = a.cx; 8 }
                            else if a.scr == View::Mine && (SUB_TOP + 30. ..SUB_TOP + 290.).contains(&(gy0 + a.pos())) { a.sv = (0, 0.); a.fy = a.sx.get(&0).copied().unwrap_or(0.); 7 }
                            else { 3 }
                        } else if a.field { 3 } else { 1 };
                    a.press.clear(); a.redo = true; a.x0 = x; a.y0 = y; return
                }
                let over = |q: f32, m: f32| if q < 0. { q * 0.35 } else if q > m { m + (q - m) * 0.35 } else { q };
                match a.way {
                    1 => { let m = a.max(); let q = over(a.fy - dy / gk, m); a.set(q) }
                    7 => { let s = a.sv.0; let m = a.smax(s); let q = over(a.fy - dx / gk, m); a.sx.insert(s, q); a.redo = true }
                    8 => { let m = a.chip_max(); a.cx = over(a.fy - dx / gk, m); a.redo = true }
                    5 => { a.drag = Some((gx - LX).clamp(0., LW) / LW * a.d); a.ctl = Some(now) }
                    10 => { a.drag = Some((a.fy + dx / 748. * (a.d * 0.3).clamp(60., 600.)).clamp(0., a.d)); a.ctl = Some(now) }
                    6 => { let m = self.mini(); let a = &mut self.a; a.pulled = true; a.from = m; a.e = 1. - (dy / 540.).clamp(0., 1.); a.redo = true }
                    13 => { let m = self.mini(); let a = &mut self.a; a.pulled = true; a.from = m; a.e = (-dy / 420.).clamp(0., 1.); a.redo = true }
                    11 => { a.pulled = true; a.dr = (1. - dy / 245.).clamp(0., 1.) }
                    12 => { a.full = false; a.what = Draw::Next; a.pulled = true; a.dr = (-dy / 245.).clamp(0., 1.) }
                    _ => {}
                }
            }
            2 if a.down => {
                a.down = false; a.pulled = false; a.redo = true; let id = std::mem::take(&mut a.press); let (dx, dy) = (x - a.x0, y - a.y0);
                let (vx, vy) = {
                    let b = a.hist.last().copied().unwrap_or((x, y, now));
                    let c = a.hist.iter().find(|q| (b.2 - q.2).as_millis() < 90).copied().unwrap_or(b);
                    let s = (b.2 - c.2).as_secs_f32();
                    if s < 0.008 || (now - b.2).as_millis() > 60 { (0., 0.) } else { ((b.0 - c.0) / s, (b.1 - c.1) / s) }
                };
                let mut ok = true;
                match a.way {
                    1 => a.v = (-vy).clamp(-4500., 4500.),
                    7 => a.sv.1 = (-vx).clamp(-4500., 4500.),
                    8 => a.cv = (-vx).clamp(-3500., 3500.),
                    2 if dx > 80. => ok = self.app_back(),
                    4 if dy < -90. => ok = false,
                    5 | 10 => if let Some(t) = a.drag.take() { a.t = t; a.ctl = Some(now); self.jump(t) },
                    6 => if a.e < 0.72 || vy > 700. { self.shrink() } else { a.et = 1. },
                    13 => if a.e > 0.25 || vy < -500. { a.et = 1. } else { a.et = 0. },
                    14 if dy > 40. => self.close_film(),
                    11 => a.drt = if a.dr < 0.65 || vy > 500. { 0. } else { 1. },
                    12 => a.drt = if a.dr > 0.3 || vy < -500. { 1. } else { 0. },
                    0 if !id.is_empty() => ok = self.act(&id),
                    0 if big => {
                        let r = a.stage(); let on = y >= r[1] && y < r[1] + r[3];
                        if a.dr > 0.5 { if on { a.drt = 0. } }
                        else if a.ad || a.raw {
                            if y < 110. && x < 110. { ok = self.app_back() }
                            else if let Some(k) = self.m.as_ref().and_then(|m| m.keys.as_ref()) { k.click(x, y, 1); k.park() }
                        } else if on {
                            if a.tap.is_some_and(|t| t.0.elapsed().as_millis() < 330 && (t.1 < 374.) == (x < 374.)) && !(260. ..490.).contains(&x) {
                                let r = x >= 374.; a.tap = None; a.ctl = None; a.flash = Some((now, r));
                                let q = a.t + if r { 10. } else { -10. }; self.jump(q)
                            } else {
                                let s = a.shown(); a.ctl = if s { None } else { Some(now) }; a.tap = Some((now, x))
                            }
                        }
                    }
                    _ => {}
                }
                if !ok { self.a.gone = true; crate::say(json!({"op": "close"})) }
            }
            _ => {}
        }
    }
    pub fn app_tick(&mut self, dt: f32) {
        let now = Instant::now(); let a = &mut self.a;
        while let Ok((k, p, c)) = a.crx.try_recv() {
            if a.cards.len() > 80 { a.cards.clear(); a.ordered.clear() }
            if p || !a.cards.contains_key(&k) { a.cards.insert(k, (p, c)); a.redo = true; a.over_ = true; self.dirty = true }
        }
        while let Ok((i, p)) = a.rx.try_recv() { a.want.remove(&i); a.pics.insert(i, p); a.redo = true; a.over_ = true; self.dirty = true }
        if a.pics.len() > 140 {
            let keep: HashSet<String> = a.lists.values().flatten().map(|i| i.id.clone()).collect();
            a.pics.retain(|k, _| k.len() > 2 && keep.contains(&k[2..]) && !k.starts_with('2'))
        }
        if !a.down {
            let m = a.max(); let mut y = a.pos(); let was = y;
            if a.v != 0. { y += a.v * dt; a.v *= (-2.8 * dt).exp(); if a.v.abs() < 25. { a.v = 0. } }
            let g = y.clamp(0., m); if g != y { a.v *= 0.6; y += (g - y) * (1. - (-16. * dt).exp()); if (g - y).abs() < 0.6 { y = g; a.v = 0. } }
            if y != was { a.set(y); self.dirty = true }
            let cm = a.chip_max(); let cx0 = a.cx;
            if a.cv != 0. { a.cx += a.cv * dt; a.cv *= (-4.0 * dt).exp(); if a.cv.abs() < 30. { a.cv = 0. } }
            let cg = a.cx.clamp(0., cm); if cg != a.cx { a.cv *= 0.5; a.cx += (cg - a.cx) * (1. - (-16. * dt).exp()); if (cg - a.cx).abs() < 0.5 { a.cx = cg; a.cv = 0. } }
            if a.cx != cx0 { a.redo = true; self.dirty = true }
            let s = a.sv.0; let m = a.smax(s); let x0 = a.sx.get(&s).copied().unwrap_or(0.); let mut x = x0;
            if a.sv.1 != 0. { x += a.sv.1 * dt; a.sv.1 *= (-3.4 * dt).exp(); if a.sv.1.abs() < 60. { a.sv.1 = 0. } }
            let g = x.clamp(0., m); if g != x { if a.sv.1 != 0. { a.sv.1 *= 0.5 } x += (g - x) * (1. - (-14. * dt).exp()); if (g - x).abs() < 0.6 { x = g } }
            a.glide = x != x0; if x != x0 { a.sx.insert(s, x); a.redo = true; a.over_ = true; self.dirty = true }
        }
        if a.film && !a.pulled {
            for (v, t, k) in [(&mut a.e, a.et, 12.), (&mut a.dr, a.drt, 15.)] {
                if *v != t { *v += (t - *v) * (1. - (-k * dt).exp()); if (t - *v).abs() < 0.004 { *v = t; a.redo = true } a.over_ = true; self.dirty = true }
            }
        }
        self.hear(now);
        let a = &mut self.a;
        if a.film && !a.cur && !a.raw && self.m.is_some() && a.loading.elapsed().as_secs() > 24 { a.raw = true; a.over_ = true; self.dirty = true }
        if a.veil.is_some_and(|v| v <= now) { a.veil = None; self.dirty = true }
        if a.play && a.cur && !a.ad && a.drag.is_none() && a.d > 0. {
            a.t = (a.t + if a.slow { 0. } else { dt * a.rate }).min(a.d);
            if a.t as u32 != a.sec { a.sec = a.t as u32; if a.show { a.over_ = true; self.dirty = true } else if !a.big() { a.redo = true; self.dirty = true } }
        }
        let s = a.shown(); if s != a.show { a.show = s; a.over_ = true; self.dirty = true }
        if a.flash.is_some_and(|f| f.0.elapsed().as_millis() > 450) { a.flash = None; a.over_ = true; self.dirty = true }
        if let Some(Ok((q, v))) = a.sug.as_ref().map(|r| r.try_recv()) {
            a.sug = None; let l = a.q.trim().to_lowercase();
            if a.field && q == a.sugq { let same = q.to_lowercase() == l; a.sugs = v.into_iter().filter(|p| same || p.to_lowercase().starts_with(&l)).collect(); a.redo = true; self.dirty = true }
        }
        let q = a.q.trim().to_string();
        if q != a.sugl { a.sugl = q.clone(); a.sugt = now; let l = q.to_lowercase(); a.sugs.retain(|p| !l.is_empty() && p.to_lowercase().starts_with(&l)); a.redo = true }
        if q != a.sugq && a.field {
            if q.is_empty() { a.sugq = q; a.sug = None }
            else if a.sugt.elapsed().as_millis() > 300 {
                a.sugq = q.clone(); let (tx, rx) = mpsc::channel(); a.sug = Some(rx);
                let w = known(&self.dir).unwrap_or_else(|| PROXY.into());
                std::thread::spawn(move || { crate::par::fast_cores(false); let v = proposals(&w, &q); let _ = tx.send((q, v)); });
            }
        }
        if let Some(c) = &self.c {
            if !c.still.get() && self.begun.is_none() && (a.queue.is_empty() || matches!(a.scr, View::Grid | View::Find) && !a.big()) && c.used.get().elapsed().as_secs() > 5 && (a.fresh.contains(&a.now) && a.sent.elapsed().as_secs() > 6 || a.sent.elapsed().as_secs() > 45) { c.freeze(true) }
        }
        if matches!(a.scr, View::Home | View::Subs | View::Mine) && !a.big() && a.sent.elapsed().as_millis() > 2500 && self.begun.is_none() && self.c.is_some() && !self.guest {
            let ready = a.fresh.contains(&a.now) && (a.list(a.now).len() > 11 || a.sent.elapsed().as_secs() > 6) || a.sent.elapsed().as_secs() > 9;
            if ready { if let Some(s) = self.a.queue.pop() { let p = self.a.path(s); self.a.now = s; self.go(&p); self.a.sent = now } }
        }
        let a = &mut self.a;
        if a.more.elapsed().as_millis() > 2500 {
            let s = a.now_();
            if a.scr != View::Mine && !a.big() && self.c.is_some() && a.list(s).len() > 5 && a.pos() > a.max() - 900. && same(&a.u, &a.path(s)) {
                a.more = now; self.run("window.f5more&&f5more()")
            }
        }
    }
    fn card(&mut self, s: usize, i: &Item) -> String {
        let pk = format!("{s}|{}", i.id); let p = self.a.pics.get(&pk).and_then(|p| p.as_ref());
        let key = format!("{pk}{}", i.far as usize + i.m.len() * 100 + i.d.len() * 10000 + i.t.len() * 100000);
        let a = &self.a;
        if a.cards.get(&key).is_some_and(|c| c.0 || p.is_none()) { return key }
        let ask = format!("{key}{}", p.is_some());
        if !a.ordered.contains(&ask) { let _ = a.ctx.send((key.clone(), s, i.clone(), p.cloned())); self.a.ordered.insert(ask); }
        key
    }
    fn wish(&mut self, v: Vec<String>) {
        let a = &mut self.a;
        let n: Vec<String> = v.into_iter().filter(|i| i.len() > 4 && !a.pics.contains_key(i) && a.want.insert(i.clone())).collect();
        if !n.is_empty() { let _ = a.tx.send(n); }
    }
    pub fn app_draw(&mut self) {
        let t0 = Instant::now(); self.dirty = false; if self.kb { self.a.redo = true }
        let (e, film) = (self.a.e, self.a.film); let mut wall = film && e == 1.;
        if !wall && self.a.redo { self.a.redo = false; self.home() }
        if film && e > 0. && self.a.over_ { self.a.over_ = false; self.cinema() }
        if !film { wall = false }
        // Only copy the full uncropped Chrome surface (0..FREE) when an ad/raw page needs direct tap pass-through (e.g. Skip Ad)
        let whole = wall && self.a.dr == 0. && !self.a.full && self.a.runs() && (self.a.raw || self.a.ad);
        if whole {
            self.out[..FREE * VW].copy_from_slice(&self.pic[..FREE * VW]);
            self.out[FREE * VW..].fill(0xff000000);
        } else if wall {
            self.out.fill(if self.a.full { 0xff000000 } else { YT_BG_PX });
        } else {
            self.out.copy_from_slice(&self.a.base);
            if film && e > 0. { blit::dim(&mut self.out, ease(e * 1.15)) }
        }
        if film && !whole {
            let r = self.a.rect(); let live = self.a.runs();
            let p = self.a.pics.get(&format!("2|{}", self.a.id)).and_then(|p| p.as_ref());
            let (s, h): (Option<&[u32]>, usize) = if live { (Some(&self.pic[MID * VW..(MID + FH) * VW]), FH) } else { (p.map(|p| &p.2[..]), FH) };
            if let Some(s) = s {
                if wall && r[0] == 0. && r[1] == 0. && r[3] as usize == h {
                    self.out[..h * VW].copy_from_slice(&s[..h * VW]);
                } else {
                    let round = if wall { 0. } else { 8. + 22. * (e * (1. - e)) * 4. };
                    fit(&mut self.out, s, h, r, round);
                }
                if !live && wall {
                    let ya = (r[1].max(0.) as usize).min(PH); let yb = ((r[1] + r[3]).max(0.) as usize).min(PH);
                    for p in &mut self.out[ya * VW..yb * VW] { *p = (*p >> 1 & 0x7f7f7f) | 0xff000000 }
                }
            } else {
                let x0 = (r[0].max(0.) as usize).min(VW); let rw = (r[2].max(0.) as usize).min(VW - x0);
                for y in (r[1].max(0.) as usize).min(PH)..((r[1] + r[3]).max(0.) as usize).min(PH) {
                    self.out[y * VW + x0..][..rw].fill(0xff181818);
                }
            }
        }
        if film && e > 0.6 && !self.a.blank { blit::lay(&mut self.out, &self.a.over, 0, 0, (e - 0.6) / 0.4, 0, H as i32) }
        if let Some((v, _)) = self.vol {
            self.g.clear(); let g = &mut self.g;
            g.rr(84., 24., 580., 78., 39., hex(YT_SURF));
            g.icon(if v > 0. { VOL } else { MUTE }, 132., 63., 36., WHITE);
            g.rr(176., 56., 450., 14., 7., WHITE.a(0.22));
            if v > 0. { g.rr(176., 56., 450. * v, 14., 7., hex(YT_RED)) }
            blit::lay(&mut self.out, blit::px(&self.g.p), 0, 0, 1., 0, 120)
        }
        blit::corners(&mut self.out, 46.); blit::turn(&mut self.fbuf, &self.out, self.flip);
        unsafe { libc::pwrite(self.fb, self.fbuf.as_ptr() as _, self.fbuf.len() * 4, 0); }
        self.frames += 1; self.spent += t0.elapsed().as_secs_f32();
    }

    /// Official YouTube browse pages: Home (feed + chips), Subs (feed), Search, You (History + Playlists), Grid (list)
    fn home(&mut self) {
        let (k, ox, oy) = (self.g.k, self.g.ox, self.g.oy);
        let mut hits: Vec<(f32, f32, f32, f32, String)> = vec![];
        let mut out = std::mem::take(&mut self.a.base); out.fill(YT_BG_PX);
        let y0 = self.a.pos(); let scr = self.a.scr; let pr = self.a.press.clone();
        let dim = |id: &str| if pr == id { 0.6 } else { 1. };
        let typing = self.a.field && scr == View::Find;
        let mini = self.a.film;
        let mut wish = vec![]; let mut put = vec![]; let mut wait_ = vec![];

        // 1. Collect cards to blit into `out`
        if scr == View::Home || scr == View::Subs {
            let s = self.a.now_(); let base = if scr == View::Home { HOME_TOP } else { SUB_TOP };
            let l = self.a.list(s).to_vec();
            for (n, i) in l.iter().enumerate() {
                let y = base + n as f32 * FEED_STEP - y0;
                if y > 1300. || y < -FEED_STEP * 1.5 { continue }
                wish.push(format!("0|{}", i.id));
                if !(-FEED_STEP..700.).contains(&y) { self.card(0, i); }
                else { put.push((0, i.clone(), FEED_X, y, format!("c{s}.{n}"))); }
            }
        } else if scr == View::Mine {
            // Horizontal History strip at the top of the You tab
            let hy = SUB_TOP + 46. - y0;
            let sx = self.a.sx.get(&0).copied().unwrap_or(0.);
            let hist = self.a.list(0).to_vec();
            for (n, i) in hist.iter().enumerate() {
                let x = 24. + n as f32 * DSTEP - sx;
                if x > 1100. || x < -DSTEP { continue }
                wish.push(format!("3|{}", i.id));
                if x < 760. && (-240. ..660.).contains(&hy) { put.push((3, i.clone(), x, hy, format!("c0.{n}"))); }
                else { self.card(3, i); }
            }
        } else if !typing {
            let s = self.a.now_(); let l = self.a.list(s).to_vec();
            for (n, i) in l.iter().enumerate() {
                let y = SUB_TOP + n as f32 * TILE - y0;
                if y > 1200. || y < -TILE * 2. { continue }
                wish.push(format!("1|{}", i.id));
                if !(-TILE..700.).contains(&y) { self.card(1, i); }
                else { put.push((1, i.clone(), 24., y, format!("c{s}.{n}"))); }
            }
        }
        for (s, i, x, y, id) in put {
            let key = self.card(s, &i); let z = SIZE[s]; let hot = pr == id;
            if let Some((_, p)) = self.a.cards.get(&key) {
                blit::put(&mut out, &p.2, p.0, (x * k + ox).round() as i32, (y * k + oy).round() as i32, if hot { 0.3 } else { 0. }, H as i32)
            } else { wait_.push((x, y, z, s)) }
            let hit_w = if s == 1 { 700. } else { z.0 };
            let hit_h = z.1 + match s { 0 => 104., 1 => 0., 3 => 72., _ => 0. };
            hits.push((x, y, hit_w, hit_h, id));
        }

        // Blit playlist preview thumbnails on the You tab before drawing overlay vector UI
        if scr == View::Mine {
            for (idx, s) in [3usize, 4].iter().enumerate() {
                let ry = SUB_TOP + 344. + idx as f32 * 136. - y0;
                if (-140. ..660.).contains(&ry) {
                    if let Some(i) = self.a.list(*s).first() {
                        if let Some(Some(p)) = self.a.pics.get(&format!("1|{}", i.id)) {
                            let r = [24. * k + ox, ry * k + oy, 196. * k, 110. * k];
                            let _ = p; // drawn below via scaled small thumb or vector card
                            let _ = r;
                        }
                    }
                }
            }
        }

        self.wish(wish); self.g.clear();
        for (x, y, z, s) in wait_ { self.g.rr(x, y, z.0, z.1, if s == 0 { 16. } else { 12. }, hex(YT_CHIP)) }

        // 2. "You" tab sections (History header + Watch later / Liked playlist rows, all fitting cleanly above DOCK!)
        if scr == View::Mine {
            let hy = SUB_TOP - y0;
            let hist_n = self.a.list(0).len();
            let wl_n = self.a.list(3).len(); let ll_n = self.a.list(4).len();
            let wl_sub = self.a.list(3).first().map(|i| i.t.clone()).unwrap_or_default();
            let ll_sub = self.a.list(4).first().map(|i| i.t.clone()).unwrap_or_default();
            let g = &mut self.g;
            g.text("History", 24., hy + 30., 28., 750, WHITE, A::L, 300.);
            if hist_n > 0 {
                g.rr(602., hy + 2., 122., 36., 18., hex(if pr == "shelf0" { YT_CHIP_H } else { YT_CHIP }));
                g.text("View all", 663., hy + 27., 19., 650, WHITE, A::M, 110.);
                hits.push((590., hy - 4., 140., 46., "shelf0".into()));
            } else {
                g.text("Videos you watch will appear here", 24., hy + 110., 22., 500, YT_SUB, A::L, 660.);
            }
            let py = SUB_TOP + 250. - y0;
            g.rr(24., py - 8., 700., 1., 0.5, WHITE.a(0.10));
            g.text("Playlists", 24., py + 28., 27., 750, WHITE, A::L, 300.);
            for (idx, (s, name, ic, cnt, sample)) in [
                (3usize, "Watch later", TIMER, wl_n, wl_sub),
                (4usize, "Liked videos", HEART_IC, ll_n, ll_sub),
            ].into_iter().enumerate() {
                let ry = py + 44. + idx as f32 * 96.;
                let id = format!("shelf{s}");
                if pr == id { g.rr(16., ry - 4., 716., 90., 14., hex(YT_SURF)); }
                g.rr(24., ry, 148., 82., 11., hex(YT_CHIP));
                g.icon(ic, 98., ry + 41., 32., WHITE.a(0.85));
                g.text(name, 192., ry + 36., 25., 700, WHITE, A::L, 490.);
                let meta = if cnt > 0 { format!("{cnt} videos{}", if sample.is_empty() { String::new() } else { format!(" · {sample}") }) } else { "No videos yet".into() };
                g.text(&meta, 192., ry + 66., 19.5, 500, YT_SUB, A::L, 500.);
                g.icon(GO, 708., ry + 41., 22., WHITE.a(0.45));
                hits.push((16., ry - 4., 716., 90., id));
            }
        }

        // 3. Empty / Loading / Error states
        let active_s = self.a.now_();
        let none = match scr {
            View::Home | View::Subs => self.a.list(active_s).is_empty(),
            View::Mine => false,
            View::Grid | View::Find => self.a.list(active_s).is_empty(),
        };
        let slow = self.a.loading.elapsed().as_secs() > 16;
        let out_ = self.a.out;
        if none && !typing {
            let asked = !self.a.asked.is_empty(); let g = &mut self.g;
            let (a, b, c) = if scr == View::Find && !asked {
                (" ".to_string(), "", "")
            } else if out_ && matches!(scr, View::Home | View::Subs) {
                ("Sign in to YouTube".into(), "Search works without signing in.", "sign")
            } else if slow {
                (if self.a.lost { "You're offline" } else if scr == View::Find { "No results found" } else { "Couldn't load videos" }.into(),
                 if self.a.lost || scr == View::Find { "Check your connection or try again." } else { "Tap retry to refresh." }, "again")
            } else { (String::new(), "", "") };
            if a.is_empty() {
                let t = self.begun.map_or(self.a.loading, |b| b).elapsed().as_secs_f32();
                g.arc(374., 330., 32., t * 320., t * 320. + 250., 5.5, hex(YT_RED));
                let w = if scr == View::Find { format!("Searching “{}”", self.a.asked) } else { "Loading YouTube…".into() };
                g.text(&w, 374., 410., 26., 600, WHITE.a(0.85), A::M, 660.);
                if t > 7. { g.text("Connection is a bit slow…", 374., 446., 21., 500, YT_SUB, A::M, 660.); }
                self.turning = true
            } else if a != " " {
                g.icon(if scr == View::Find { FIND } else { PLAY }, 374., 286., 68., WHITE.a(0.24));
                g.text(&a, 374., 374., 30., 700, WHITE, A::M, 660.);
                g.text(b, 374., 410., 23., 500, YT_SUB, A::M, 660.);
                if !c.is_empty() {
                    g.rr(244., 444., 260., 72., 36., WHITE.a(dim(c)));
                    g.text(if c == "sign" { "Sign in" } else { "Retry" }, 374., 489., 27., 700, hex(YT_BG), A::M, 200.);
                    hits.push((230., 434., 290., 92., c.into()))
                }
            }
        }

        // 4. Official Top Header + Category Filter Chips (Home) / Search Bar (Find)
        {
            let (q, asked, past) = (self.a.q.clone(), self.a.asked.clone(), self.a.past.clone());
            let pre = self.loc.pre.clone(); let bat = pages::charge(); let chip_sel = self.a.chip; let cx = self.a.cx;
            let src = self.a.src; let g = &mut self.g;
            let top_h = if scr == View::Home { HOME_TOP - 4. } else { HEAD_H };
            g.rr(-60., -60., 868., top_h + 60., 1., hex(YT_BG));
            // Compact status line
            g.text(&pages::clock().0, 28., 25., 20., 600, WHITE.a(0.68), A::L, 120.);
            g.text(&bat, 720., 25., 20., 600, WHITE.a(0.68), A::R, 120.);

            match scr {
                View::Home => {
                    draw_yt_logo(g, 24., 38.);
                    g.disc(698., 53., 26., hex(if pr == "find" { YT_CHIP_H } else { YT_BG }));
                    g.icon(FIND, 698., 53., 30., WHITE.a(dim("find")));
                    hits.push((636., 24., 112., 62., "find".into()));
                    // Horizontally scrollable official YouTube filter chips
                    let mut x = 24. - cx;
                    for (i, (label, _)) in CHIPS.iter().enumerate() {
                        let tw = g.text(label, 0., 0., 21.5, 650, C(0, 0, 0, 0.), A::L, 300.) / k;
                        let cw = tw + 34.;
                        let id = format!("chip{i}"); let on = i == chip_sel;
                        if x + cw > -20. && x < 768. {
                            let bg = if on { WHITE } else if pr == id { hex(YT_CHIP_H) } else { hex(YT_CHIP) };
                            let fg = if on { hex(YT_BG) } else { WHITE };
                            g.rr(x, 86., cw, 40., 10., bg);
                            g.text(label, x + cw / 2., 113.5, 21.5, if on { 700 } else { 600 }, fg, A::M, tw + 16.);
                            hits.push((x.max(0.), 82., (x + cw).min(748.) - x.max(0.), 50., id));
                        }
                        x += cw + 10.;
                    }
                    g.rr(-60., 136., 868., 1., 0.5, WHITE.a(0.10));
                }
                View::Subs | View::Mine => {
                    g.text(if scr == View::Subs { "Subscriptions" } else { "You" }, 24., 68., 32., 800, WHITE, A::L, 560.);
                    g.disc(698., 53., 26., hex(if pr == "find" { YT_CHIP_H } else { YT_BG }));
                    g.icon(FIND, 698., 53., 30., WHITE.a(dim("find")));
                    hits.push((636., 24., 112., 62., "find".into()));
                    g.rr(-60., HEAD_H - 1., 868., 1., 0.5, WHITE.a(0.10));
                }
                View::Grid => {
                    g.icon(BACK, 44., 56., 30., WHITE.a(dim("back"))); hits.push((0., 24., 84., 66., "back".into()));
                    g.text(SHELF[src].0, 82., 67., 30., 750, WHITE, A::L, 540.);
                    g.icon(FIND, 698., 53., 30., WHITE.a(dim("find"))); hits.push((636., 24., 112., 62., "find".into()));
                    g.rr(-60., HEAD_H - 1., 868., 1., 0.5, WHITE.a(0.10));
                }
                View::Find => {
                    g.icon(BACK, 42., 58., 28., WHITE.a(dim("back"))); hits.push((0., 26., 76., 66., "back".into()));
                    g.rr(76., 33., 648., 50., 25., hex(YT_CHIP));
                    let t = format!("{q}{pre}");
                    let long = if t.is_empty() { 0. } else { g.text(&t, 0., 0., 25., 600, C(0, 0, 0, 0.), A::L, 5000.) / k };
                    let show: String = { let mut u = t.clone(); while long > 510. && !u.is_empty() && g.text(&u, 0., 0., 25., 600, C(0, 0, 0, 0.), A::L, 5000.) / k > 510. { u.remove(0); } u };
                    if t.is_empty() { g.text("Search YouTube", 104., 67., 25., 500, YT_SUB, A::L, 490.); }
                    else { g.text(&show, 104., 67., 25., 600, WHITE, A::L, 530.); }
                    if typing { let w = long.min(510.); g.rr(106. + w, 42., 3., 32., 1.5, hex(YT_RED)) }
                    hits.push((76., 26., 560., 66., "find".into()));
                    if !t.is_empty() { g.icon(X, 692., 58., 23., WHITE.a(0.8 * dim("clear"))); hits.push((648., 26., 96., 66., "clear".into())) }
                    g.rr(-60., HEAD_H - 1., 868., 1., 0.5, WHITE.a(0.10));

                    if typing {
                        let sugs = self.a.sugs.clone(); let me = t.trim().to_lowercase();
                        let v: Vec<(&str, String, String)> = if !me.is_empty() {
                            std::iter::once((FIND, t.trim().to_string(), "typed".to_string()))
                                .chain(sugs.iter().enumerate().filter(|(_, p)| p.to_lowercase() != me).map(|(i, p)| (FIND, p.clone(), format!("sug{i}"))))
                                .take(4).collect()
                        } else {
                            past.iter().take(4).enumerate().map(|(i, p)| (TIMER, p.clone(), format!("past{i}"))).collect()
                        };
                        if v.is_empty() {
                            for (i, l) in TOPICS.iter().take(6).enumerate() {
                                let (x, y) = (24. + (i % 2) as f32 * 356., 118. + (i / 2) as f32 * 68.);
                                let id = format!("topic{i}");
                                g.rr(x, y, 344., 56., 28., hex(if pr == id { YT_CHIP_H } else { YT_CHIP }));
                                g.text(l, x + 172., y + 37., 24., 600, WHITE, A::M, 320.);
                                hits.push((x, y - 4., 344., 64., id))
                            }
                        }
                        for (i, (ic, p, id)) in v.iter().enumerate() {
                            let y = 114. + i as f32 * 60.;
                            if pr == *id { g.rr(16., y, 716., 56., 14., hex(YT_SURF)) }
                            g.icon(ic, 56., y + 28., 26., YT_SUB);
                            g.text(p, 94., y + 37., 26., 600, WHITE, A::L, 610.);
                            hits.push((16., y, 716., 60., id.clone()))
                        }
                    } else if asked.is_empty() {
                        g.text("Explore topics", 24., 154., 26., 700, WHITE, A::L, 400.);
                        for (i, l) in TOPICS.iter().enumerate() {
                            let (x, y) = (24. + (i % 2) as f32 * 356., 176. + (i / 2) as f32 * 78.);
                            let id = format!("topic{i}");
                            g.rr(x, y, 344., 64., 16., hex(if pr == id { YT_CHIP_H } else { YT_CHIP }));
                            g.text(l, x + 172., y + 41., 25., 600, WHITE, A::M, 320.);
                            hits.push((x, y - 4., 344., 72., id))
                        }
                    }
                }
            }
        }

        // 5. Official 4-Tab Bottom Navigation Bar (Home | Search | Subs | You) — safely inside 0..666 upright cover zone!
        if !self.kb {
            let g = &mut self.g;
            g.rr(-60., DOCK, 868., 180., 1., hex(YT_BG));
            g.rr(-60., DOCK, 868., 1., 0.5, WHITE.a(0.11));
            let tabs = [
                ("Home", "home", scr == View::Home || scr == View::Grid && !matches!(self.a.src, 0 | 2..=4), HOME_ON, HOME_OFF),
                ("Search", "look", scr == View::Find, FIND, FIND),
                ("Subs", "subs", scr == View::Subs || scr == View::Grid && self.a.src == 2, SUBS_IC, SUBS_IC),
                ("You", "mine", scr == View::Mine || scr == View::Grid && matches!(self.a.src, 0 | 3 | 4), YOU_IC, YOU_IC),
            ];
            let tw = 748. / 4.;
            for (i, (label, id, on, ic_on, ic_off)) in tabs.into_iter().enumerate() {
                let cx = tw * (i as f32 + 0.5);
                let col = if on { WHITE } else { WHITE.a(0.58) }.a(dim(id));
                g.icon(if on { ic_on } else { ic_off }, cx, DOCK + 24., 27., col);
                g.text(label, cx, DOCK + 56., 18., if on { 700 } else { 500 }, col, A::M, 170.);
                hits.push((i as f32 * tw, DOCK, tw, 94., id.to_string()));
            }
        }

        // 6. Official Docked YouTube Mini-Player Bar (right above Bottom Nav!)
        if mini && !self.kb {
            let (t, c, pl, f) = (self.a.title.clone(), self.a.ch.clone(), self.a.play, if self.a.d > 0. { (self.a.t / self.a.d).clamp(0., 1.) } else { 0. });
            let g = &mut self.g;
            g.rr(-60., MINI_Y, 868., DOCK - MINI_Y, 1., hex(YT_SURF));
            g.rr(-60., MINI_Y, 868., 1., 0.5, WHITE.a(0.10));
            g.text(if t.is_empty() { "YouTube" } else { &t }, 154., MINI_Y + 35., 22., 650, WHITE, A::L, 440.);
            g.text(&c, 154., MINI_Y + 62., 18.5, 500, YT_SUB, A::L, 440.);
            g.icon(if pl { PAUSE } else { PLAY }, 636., MINI_Y + 41., 32., WHITE.a(dim("play")));
            g.icon(X, 706., MINI_Y + 41., 24., WHITE.a(0.82 * dim("shut")));
            // Flush bottom red progress bar
            g.rr(0., DOCK - 3.5, 748., 3.5, 1., WHITE.a(0.18));
            if f > 0. { g.rr(0., DOCK - 3.5, (748. * f).max(6.), 3.5, 1., hex(YT_RED)) }
            hits.push((0., MINI_Y, 594., DOCK - MINI_Y, "big".into()));
            hits.push((594., MINI_Y, 78., DOCK - MINI_Y, "play".into()));
            hits.push((672., MINI_Y, 76., DOCK - MINI_Y, "shut".into()));
        }

        // 7. On-screen keyboard (for Search)
        if self.kb {
            let (k_, a, b) = (self.g.k, self.g.ox, self.g.oy); (self.g.k, self.g.ox, self.g.oy) = (1., 0., 0.);
            let y = KY * k_ + b; self.g.rr(-60., y, 868., 500., 1., hex(NIGHT));
            (self.g.k, self.g.ox, self.g.oy) = (k_, a, b);
            self.hits = apps::keyboard(&mut self.g, &self.loc, &self.press, KY + 6., 348.)
        } else { self.hits.clear() }

        if self.note.contains("again") {
            let n = self.note.clone();
            self.g.rr(150., 500., 448., 58., 29., hex(YT_SURF));
            self.g.text(&n, 374., 537., 23., 600, WHITE, A::M, 420.);
            hits.push((100., 220., 548., 400., "again".into()))
        }
        blit::lay(&mut out, blit::px(&self.g.p), 0, 0, 1., 0, H as i32);
        self.g.clear(); self.a.base = out;
        if !self.a.big() { self.a.hits = hits }
    }

    /// Official YouTube Watch Page: player overlay + always-visible info/actions/Up Next below 16:9 video + bottom sheet drawer
    fn cinema(&mut self) {
        let (k, ox, oy) = (self.g.k, self.g.ox, self.g.oy); self.g.clear();
        let mut hits: Vec<(f32, f32, f32, f32, String)> = vec![];
        let pr = self.a.press.clone(); let dim = |id: &str| if pr == id { 0.55 } else { 1. };
        let u = |v: f32| (v - oy) / k;
        let r = self.a.stage(); let (top, bot) = (u(r[1]), u(r[1] + r[3])); let mid = (top + bot) / 2.;
        let dr = self.a.dr; let a = &self.a; let shown = a.shown();
        let (t, d, pl, live, full, ad) = (a.drag.unwrap_or(a.t), a.d, a.play, a.live, a.full, a.ad);
        let a_veil = a.full_at.is_some_and(|f| f.elapsed().as_millis() < 5900) && a.cur;
        let er = a.er.clone(); let raw = a.raw; let rate_ = a.rate;
        let (title, ch, info, drag, flash, runs) = (a.title.clone(), a.ch.clone(), a.info.clone(), a.drag.is_some(), a.flash, a.runs());
        let id2 = format!("2|{}", a.id);
        let next0 = a.list(NEXT_).first().cloned();
        let g = &mut self.g;

        // 1. Player Scrim & Controls Overlay (strictly over the video area!)
        if shown {
            let h = if full { 860. } else { bot - top };
            g.rr(-60., if full { -60. } else { top }, 868., h, 1., C(0, 0, 0, 0.48));
        }
        if raw || ad {
            g.disc(48., 48., 30., C(0, 0, 0, 0.58)); g.icon(DOWN, 48., 50., 34., WHITE);
        } else if dr < 0.3 && (shown || !runs || a_veil) {
            // Top bar over video: Minimize chevron left, Captions + Fullscreen right
            g.disc(48., top + 40., 26., C(0, 0, 0, if shown { 0.0 } else { 0.45 }));
            g.icon(DOWN, 48., top + 42., 34., WHITE.a(dim("back")));
            hits.push((0., top, 96., 84., "back".into()));
            if full {
                let tt = if title.is_empty() { "YouTube" } else { &title };
                g.text(tt, 96., top + 48., 26., 700, WHITE, A::L, 480.);
                g.text(&ch, 96., top + 78., 20., 500, WHITE.a(0.75), A::L, 480.);
            }
            if runs && shown {
                g.icon(CC_IC, 636., top + 40., 30., WHITE.a(dim("cc")));
                hits.push((604., top, 64., 80., "cc".into()));
                g.icon(SPD_IC, 698., top + 40., 30., if (rate_ - 1.).abs() > 0.01 { hex(YT_RED) } else { WHITE }.a(dim("speed")));
                hits.push((668., top, 80., 80., "speed".into()));
            }
        }

        // Error or loading spinner over video
        if !er.is_empty() {
            let s = er.to_lowercase().contains("sign in");
            g.rr(-60., top, 868., bot - top, 1., C(0, 0, 0, 0.78));
            g.para(&er, 74., mid - 68., 600., 26., 650, Some(WHITE), 3, A::M);
            g.rr(244., mid + 24., 260., 68., 34., WHITE);
            g.text(if s { "Sign in" } else { "Retry" }, 374., mid + 67., 26., 700, hex(YT_BG), A::M, 200.);
            hits.push((230., mid + 14., 290., 88., if s { "sign" } else { "load" }.into()))
        } else if !runs {
            let tt = self.a.loading.elapsed().as_secs_f32();
            g.arc(374., mid, 32., tt * 320., tt * 320. + 250., 5.5, WHITE);
            self.turning = true
        }

        // Center circular YouTube controls + bottom-of-video red scrubber
        if shown {
            if drag {
                g.rr(274., mid - 46., 200., 82., 18., C(0, 0, 0, 0.72));
                g.text(&clock(t), 374., mid + 16., 54., 700, WHITE, A::M, 180.);
            } else {
                for (x, ic, id, rad) in [(184., RE, "less", 38.), (374., if pl { PAUSE } else { PLAY }, "play", 48.), (564., FF, "plus", 38.)] {
                    let q = if pr == id { 0.90 } else { 1. };
                    g.disc(x, mid, rad * q, C(0, 0, 0, 0.56));
                    if id == "play" {
                        g.icon(ic, if pl { x } else { x + 3. }, mid, 46. * q, WHITE);
                    } else {
                        g.icon(ic, x, mid, 42. * q, WHITE);
                        g.text("10", x, mid + 6., 15., 800, WHITE, A::M, 30.);
                    }
                    hits.push((x - 76., mid - 76., 152., 152., id.into()))
                }
            }
            let by = if full { 616. } else { bot - 16. };
            if live && d < 1. {
                g.disc(38., by - 26., 6., hex(YT_RED));
                g.text("LIVE", 52., by - 18., 21., 750, WHITE, A::L, 80.);
            } else {
                let f = if d > 0. { (t / d).clamp(0., 1.) } else { 0. };
                let z = if drag { 5. } else { 3. };
                g.text(&clock(t), LX, by - 20., 21., 700, WHITE, A::L, 110.);
                let tw = g.text(&clock(t), 0., 0., 21., 700, C(0, 0, 0, 0.), A::L, 110.) / k;
                g.text(&format!(" / {}", clock(d)), LX + tw, by - 20., 21., 500, WHITE.a(0.68), A::L, 140.);
                g.rr(LX, by - z, LW, 2. * z, z, WHITE.a(0.32));
                if f > 0. { g.rr(LX, by - z, (LW * f).max(2. * z), 2. * z, z, hex(YT_RED)) }
                g.disc(LX + LW * f, by, if drag { 14. } else { 9.5 }, hex(YT_RED));
                hits.push((0., by - 28., 670., 52., "line".into()))
            }
            g.icon(if full { LESS } else { FULL }, 706., by - 28., 28., WHITE.a(dim("fill")));
            hits.push((666., by - 58., 82., 66., "fill".into()));
        }

        // Double-tap -10s / +10s ripple feedback
        if let Some((_, right)) = flash {
            let x = if right { 574. } else { 174. };
            g.disc(x, mid, 52., C(0, 0, 0, 0.56));
            g.icon(if right { FF } else { RE }, x, mid, 48., WHITE);
            g.text("10", x, mid + 6., 16., 800, WHITE, A::M, 32.);
        }

        // 2. Always-visible Official YouTube Watch Page below 16:9 video (when !full and !raw and !ad and drawer closed)
        let mut wish = vec![id2]; let mut cards = vec![];
        if !full && !raw && !ad && dr < 0.99 {
            let py = bot;
            let a_info = 1. - dr;
            let tt = if title.is_empty() { "Loading video…" } else { &title };
            let (_, th) = g.para(tt, 24., py + 8., 700., 23.5, 750, Some(WHITE.a(a_info)), 2, A::L);
            let cy = py + 8. + th.min(62.) + 20.;
            // Channel avatar + channel name + views/date
            if !ch.is_empty() {
                draw_avatar(g, &ch, 40., cy, 16.);
                let cw = g.text(&ch, 68., cy + 6.5, 20.5, 700, WHITE.a(a_info), A::L, 380.) / k;
                if !info.is_empty() { g.text(&format!("· {info}"), 78. + cw, cy + 6.5, 18., 500, YT_SUB.a(a_info), A::L, (644. - cw).max(80.)); }
            }
            // Official YouTube Action Pills row
            let ay = cy + 24.;
            let spd_lbl = if (rate_ - 1.).abs() < 0.01 { "Speed".to_string() } else { format!("{rate_}×") };
            let pills: [(&str, &str, &str, bool); 4] = [
                (CC_IC, "Captions", "cc", false),
                (SPD_IC, &spd_lbl, "speed", (rate_ - 1.).abs() > 0.01),
                (NEXT_IC, "Up next", "next", false),
                (FULL, "Fullscreen", "fill", false),
            ];
            let mut px = 24.;
            for (ic, lbl, id, active) in pills {
                let tw = g.text(lbl, 0., 0., 20., 650, C(0, 0, 0, 0.), A::L, 200.) / k;
                let pw = tw + 52.;
                let bg = if active { WHITE.a(a_info) } else if pr == id { hex(YT_CHIP_H).a(a_info) } else { hex(YT_CHIP).a(a_info) };
                let fg = if active { hex(YT_BG).a(a_info) } else { WHITE.a(a_info) };
                g.rr(px, ay, pw, 40., 20., bg);
                g.icon(ic, px + 22., ay + 20., 20., fg);
                g.text(lbl, px + 39., ay + 27., 20., 650, fg, A::L, tw + 12.);
                if dr < 0.1 { hits.push((px, ay - 4., pw, 48., id.into())); }
                px += pw + 10.;
            }
            // Next video preview card right below pills (safely above y=664)
            let ny = ay + 50.;
            if ny < 646. {
                g.rr(24., ny - 4., 700., 1., 0.5, WHITE.a(0.10 * a_info));
                if let Some(nxt) = &next0 {
                    wish.push(format!("3|{}", nxt.id));
                    g.rr(24., ny + 4., 700., 68., 12., hex(if pr == format!("c{NEXT_}.0") { YT_CHIP_H } else { YT_SURF }).a(a_info));
                    g.text("UP NEXT", 40., ny + 26., 15., 750, YT_SUB.a(a_info), A::L, 120.);
                    g.text(&nxt.t, 40., ny + 54., 20.5, 650, WHITE.a(a_info), A::L, 588.);
                    g.icon(PLAY, 688., ny + 38., 24., WHITE.a(0.85 * a_info));
                    if dr < 0.1 { hits.push((24., ny, 700., 76., format!("c{NEXT_}.0"))); }
                }
            }
        }

        // 3. Up Next / Playback Speed Bottom Sheet Drawer (slides up over lower panel)
        if dr > 0. {
            let s = (1. - dr) * 280.; let y = bot + s; let what = self.a.what;
            let c = WHITE.a(dr);
            g.rr(0., y, 748., 340., 22., hex(YT_SURF).a(dr));
            g.rr(344., y + 8., 60., 4.5, 2.25, WHITE.a(0.30 * dr));
            let head = match what { Draw::Speed => "Playback speed", _ => "Up next" };
            g.text(head, 24., y + 40., 25., 750, c, A::L, 400.);
            g.icon(X, 704., y + 32., 22., WHITE.a(0.78 * dr));
            if dr > 0.8 { hits.push((660., y, 88., 56., "close_dr".into())); }
            if what == Draw::Next || what == Draw::None {
                let sx = self.a.sx.get(&NEXT_).copied().unwrap_or(0.);
                for (n, i) in self.a.list(NEXT_).iter().enumerate() {
                    let x = 24. + n as f32 * DSTEP - sx;
                    if !(-DSTEP..1100.).contains(&x) { continue }
                    wish.push(format!("3|{}", i.id));
                    if x < 760. { cards.push((i.clone(), x, y + 52., format!("c{NEXT_}.{n}"))) }
                }
                if cards.is_empty() { self.g.text("Loading Up next…", 374., y + 140., 22., 560, YT_SUB.a(dr), A::M, 300.); }
            } else {
                let v: Vec<(String, bool)> = RATES.iter().map(|r| (if *r == 1. { "Normal".into() } else { format!("{r}×") }, (rate_ - r).abs() < 0.01)).collect();
                let (mut x, mut yy) = (24., y + 60.);
                for (n, (l, on)) in v.iter().enumerate() {
                    let w = (g.text(l, 0., 0., 24., 700, C(0, 0, 0, 0.), A::L, 300.) / k + 50.).max(110.);
                    if x + w > 726. { x = 24.; yy += 70. }
                    if yy > 650. { break }
                    let id = format!("o{n}");
                    g.rr(x, yy, w, 58., 29., if *on { WHITE.a(dr) } else { hex(YT_CHIP).a(dr) }.a(dim(&id)));
                    g.text(l, x + w / 2., yy + 37., 24., 700, if *on { hex(YT_BG).a(dr) } else { c }, A::M, 300.);
                    hits.push((x - 4., yy - 4., w + 8., 66., id));
                    x += w + 12.
                }
            }
        }

        self.a.over.copy_from_slice(blit::px(&self.g.p)); self.g.clear();
        let mut over = std::mem::take(&mut self.a.over);
        for (i, x, y, id) in cards {
            let key = self.card(3, &i);
            if let Some((_, p)) = self.a.cards.get(&key) {
                blit::put(&mut over, &p.2, p.0, (x * k + ox).round() as i32, (y * k + oy).round() as i32, if pr == id { 0.3 } else { 0. }, H as i32)
            }
            hits.push((x, y, 248., 212., id))
        }
        self.a.blank = over.iter().all(|p| *p == 0);
        self.a.over = over;
        self.wish(wish);
        if self.a.big() { self.a.hits = hits; self.hits.clear() }
    }
}

impl App {
    fn fill(&mut self, i: Item) {
        self.len = i.d.split(':').try_fold(0., |a, p| p.trim().parse::<f32>().ok().map(|p| a * 60. + p)).unwrap_or(0.);
        self.live = !i.d.is_empty() && self.len == 0.;
        self.id = i.id; self.title = i.t; self.ch = i.ch; self.info = i.m;
        self.er.clear(); self.sx.insert(NEXT_, 0.); self.play = false; self.wait = true;
        self.ad = false; self.end = false; self.cur = false; self.t = 0.; self.d = 0.;
        self.ctl = None; self.hung = false; self.rate = 1.; self.raw = false;
        self.seeked = None; self.full_at = None; self.veil = None; self.gap = None; self.calm = None;
        self.loading = Instant::now(); self.drt = 0.; self.over_ = true; self.redo = true
    }
}
const RATES: [f32; 6] = [0.5, 0.75, 1., 1.25, 1.5, 2.];
