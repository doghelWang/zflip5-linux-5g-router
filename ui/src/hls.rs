//! Many channels offer the same picture in up to eight qualities. The player opens every one of them before it shows
//! anything, and far-away servers need seconds for each. This reads the list first and keeps a single quality.
use std::{process::{Command, Stdio}, sync::mpsc, time::{Duration, Instant}};
pub const UA: &str = "Mozilla/5.0 (X11; Linux aarch64) AppleWebKit/537.36 Chrome/128 Safari/537.36";

const BEST: u64 = 1_700_000; // bits per second: enough for a 748 dot wide picture, and light on mobile data

/// What to hand to the player, and through which proxy ("" = directly).
pub struct Way { pub url: String, pub proxy: String, pub took: f32 }
pub const PROXY: &str = "http://127.0.0.1:7892";

fn fetch(url: &str, proxy: &str, part: bool) -> Option<(Vec<u8>, String)> {
    let mut c = Command::new("curl");
    // Like the player, this does not check certificates: several broadcasters let theirs expire.
    c.args(["-4", "-gfsSLk", "--compressed", "--proto", "=http,https", "--proto-redir", "=http,https", "--connect-timeout", "7", "--max-time", "12", "-A", UA, "-w", "\n%{url_effective}"]);
    if proxy.is_empty() { c.args(["--noproxy", "*"]); } else { c.args(["-x", proxy]); }
    if part { c.args(["-r", "0-60000", "--max-filesize", "30000000"]); } else { c.args(["--max-filesize", "1500000"]); }
    let o = c.args(["--", url]).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    if !o.status.success() { return None; }
    let i = o.stdout.iter().rposition(|b| *b == 10)?;
    Some((o.stdout[..i].to_vec(), String::from_utf8_lossy(&o.stdout[i + 1..]).into_owned()))
}
/// Follows one way down to a real piece of film. Only then is the way good: lists often answer where the film itself is blocked.
/// A way that worked before is trusted after its first list (`known`).
fn walk(url: &str, proxy: &str, file: &str, known: bool) -> Option<String> {
    if !url.split(['?', '#']).next()?.to_ascii_lowercase().contains("m3u") && !url.contains("jmp2.uk") { return Some(url.into()); }
    let (body, base) = fetch(url, proxy, false)?;
    let t = String::from_utf8_lossy(&body).into_owned();
    if !t.trim_start_matches('\u{feff}').trim_start().starts_with("#EXTM3U") { return None; }
    let (mut play, mut list, mut at) = (base.clone(), t.clone(), base.clone());
    if t.contains("#EXT-X-STREAM-INF") {
        let (small, alone, v) = shorten(&t, &base)?;
        if alone { play = v.clone() } else { std::fs::write(file, small).ok()?; play = file.into() }
        if known { return Some(play) }
        let (b, e) = fetch(&v, proxy, false)?; list = String::from_utf8_lossy(&b).into_owned(); at = e;
    }
    let piece = list.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).next_back()?;
    (fetch(&join(&at, piece), proxy, true)?.0.len() > 1000).then_some(play)
}
/// Tries the ways side by side; the first that brings film wins. `last` is the way that worked before and gets a head start.
pub fn find(url: String, last: Option<String>, tag: String, done: impl Fn(Option<Way>) + Send + 'static) {
    std::thread::spawn(move || {
        let (tx, rx) = mpsc::channel(); let t0 = Instant::now();
        for (i, p) in ["", PROXY].into_iter().enumerate() {
            let (tx, url, file) = (tx.clone(), url.clone(), format!("{tag}-{i}.m3u8"));
            // The direct way goes first: it costs the proxy nothing when it works.
            let known = last.as_deref() == Some(p);
            let wait = match &last { Some(l) if l == p => 0, Some(_) => 5000, None => i as u64 * 1500 };
            std::thread::spawn(move || { std::thread::sleep(Duration::from_millis(wait)); let _ = tx.send(walk(&url, p, &file, known).map(|u| (u, p))); });
        }
        drop(tx);
        done(rx.iter().flatten().next().map(|(url, p)| Way { url, proxy: p.into(), took: t0.elapsed().as_secs_f32() }));
    });
}
pub fn host(u: &str) -> String { u.split("://").nth(1).unwrap_or("").split(['/', '?']).next().unwrap_or("").into() }

fn attr<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let mut rest = line.split_once(':')?.1;
    loop {
        let (k, r) = rest.split_once('=')?;
        let (v, next) = if let Some(q) = r.strip_prefix('"') { let (v, n) = q.split_once('"')?; (v, n.strip_prefix(',').unwrap_or(n)) } else { r.split_once(',').unwrap_or((r, "")) };
        if k.trim() == key { return Some(v.trim()); }
        rest = next;
    }
}
fn join(base: &str, u: &str) -> String {
    let full = join_raw(base, u);
    // Some servers reject addresses that still contain "../".
    let (path, tail) = full.split_at(full.find(['?', '#']).unwrap_or(full.len()));
    let Some(start) = path.find("://").and_then(|i| path[i + 3..].find('/').map(|j| i + 3 + j)) else { return full };
    if !path.contains("/.") { return full; }
    let mut out: Vec<&str> = vec![];
    for p in path[start + 1..].split('/') { match p { ".." => { out.pop(); } "." => {} p => out.push(p) } }
    format!("{}/{}{tail}", &path[..start], out.join("/"))
}
fn join_raw(base: &str, u: &str) -> String {
    let l = u.to_ascii_lowercase();
    if l.starts_with("http://") || l.starts_with("https://") { return u.into(); }
    let host_at = base.find("://").map(|i| i + 3).unwrap_or(0);
    if let Some(r) = u.strip_prefix("//") { return format!("{}//{r}", &base[..host_at.saturating_sub(2)]); }
    let clean = base.split(['?', '#']).next().unwrap_or(base);
    let root = clean[host_at..].find('/').map(|i| i + host_at).unwrap_or(clean.len());
    if u.starts_with('/') { return format!("{}{u}", &clean[..root]); }
    if u.starts_with('?') { return format!("{clean}{u}"); }
    let dir = clean[root..].rfind('/').map(|i| i + root).unwrap_or(clean.len());
    format!("{}/{u}", &clean[..dir])
}
/// Keeps the best quality that is not too heavy, with the one sound track that belongs to it.
/// Gives the list, whether that quality stands alone (no separate sound), and its address.
fn shorten(body: &str, base: &str) -> Option<(String, bool, String)> {
    let lines: Vec<&str> = body.trim_start_matches('\u{feff}').lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    if !lines.first()?.starts_with("#EXTM3U") { return None; }
    let mut all: Vec<(u64, bool, &str, &str)> = vec![];
    for (i, l) in lines.iter().enumerate() {
        if !l.starts_with("#EXT-X-STREAM-INF:") { continue; }
        let Some(u) = lines[i + 1..].iter().find(|x| !x.starts_with('#')) else { continue };
        let c = attr(l, "CODECS").unwrap_or("").to_ascii_lowercase();
        let height = attr(l, "RESOLUTION").and_then(|r| r.split_once(['x', 'X'])).and_then(|r| r.1.parse::<u32>().ok());
        // The board decodes H.264 up to 1080p; sound-only entries are a last resort.
        let good = (c.is_empty() || c.contains("avc")) && height.unwrap_or(0) <= 1088;
        all.push((attr(l, "BANDWIDTH").and_then(|b| b.parse().ok()).unwrap_or(0), good, l, u));
    }
    let good: Vec<_> = all.iter().filter(|v| v.1).collect();
    let from = if good.is_empty() { all.iter().collect() } else { good };
    let v = from.iter().filter(|v| v.0 <= BEST).max_by_key(|v| v.0).or_else(|| from.iter().min_by_key(|v| v.0))?;
    let mut out = String::from("#EXTM3U\n#EXT-X-VERSION:6\n"); let mut alone = true;
    if let Some(g) = attr(v.2, "AUDIO") {
        let mut m: Vec<&&str> = lines.iter().filter(|l| l.starts_with("#EXT-X-MEDIA:") && attr(l, "TYPE") == Some("AUDIO") && attr(l, "GROUP-ID") == Some(g)).collect();
        m.sort_by_key(|l| attr(l, "DEFAULT") != Some("YES"));
        if let Some(l) = m.first() { out += &match attr(l, "URI") { Some(u) => { alone = false; l.replace(&format!("\"{u}\""), &format!("\"{}\"", join(base, u))) }, None => l.to_string() }; out.push('\n'); }
    }
    // Subtitles and captions are left out, so their groups must not be named.
    let mut tag = v.2.to_string();
    for k in ["SUBTITLES", "CLOSED-CAPTIONS", "VIDEO"] { if let Some(x) = attr(&tag, k).map(str::to_string) { tag = tag.replace(&format!(",{k}=\"{x}\""), "").replace(&format!(",{k}={x}"), ""); } }
    out += &format!("{tag}\n{}\n", join(base, v.3));
    Some((out, alone, join(base, v.3)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keeps_one() {
        let m = "#EXTM3U\n#EXT-X-MEDIA:TYPE=AUDIO,GROUP-ID=\"a\",NAME=\"x, y\",URI=\"s/en.m3u8\"\n#EXT-X-MEDIA:TYPE=AUDIO,GROUP-ID=\"a\",NAME=\"z\",DEFAULT=YES,URI=\"s/zh.m3u8\"\n#EXT-X-STREAM-INF:BANDWIDTH=900000,CODECS=\"avc1.4d,mp4a\",AUDIO=\"a\",SUBTITLES=\"t\"\nlow.m3u8?k=1\n#EXT-X-STREAM-INF:AVERAGE-BANDWIDTH=1,BANDWIDTH=1600000,CODECS=\"avc1.4d,mp4a\",AUDIO=\"a\",SUBTITLES=\"t\"\n/v/mid.m3u8\n#EXT-X-STREAM-INF:BANDWIDTH=1650000,CODECS=\"hvc1\"\nhevc.m3u8\n#EXT-X-STREAM-INF:BANDWIDTH=8000000\nhigh.m3u8\n";
        let (s, alone, _) = shorten(m, "https://h.tv/a/b/m.m3u8?t=/x/").unwrap(); assert!(!alone);
        assert!(s.contains("https://h.tv/v/mid.m3u8\n") && s.contains("URI=\"https://h.tv/a/b/s/zh.m3u8\""), "{s}");
        assert!(!s.contains("low") && !s.contains("hevc") && !s.contains("en.m3u8") && !s.contains("SUBTITLES"), "{s}");
    }
    #[test]
    fn leaves_simple_lists() { assert!(shorten("#EXTM3U\n#EXTINF:5,\na.ts\n", "http://h/a.m3u8").is_none()); assert!(shorten("<html>", "http://h/").is_none()); }
    #[test]
    fn joins() {
        assert_eq!(join("https://h/a/m.m3u8?x=/y", "c.m3u8"), "https://h/a/c.m3u8");
        assert_eq!(join("https://h/a/m.m3u8", "../c.m3u8"), "https://h/c.m3u8"); assert_eq!(join("https://h/a/b/m.m3u8", "../../../x/./c.m3u8?p=../q"), "https://h/x/c.m3u8?p=../q");
        assert_eq!(join("https://h", "/c"), "https://h/c");
        assert_eq!(join("https://h/a", "//z/c"), "https://z/c");
    }
}
