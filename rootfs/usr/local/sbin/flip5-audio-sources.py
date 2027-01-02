#!/usr/bin/python3
"""Compliant free music radio stations and public podcast RSS directory for flip5-music.
All entries are official public broadcast streams, listener-supported non-commercial radio
(SomaFM, Radio Swiss), or official public RSS podcast feeds + Apple Podcasts Search API.
Users can also add custom stations/feeds in /etc/flip5/audio-sources.json:
  {"radios": [{"name": "...", "sub": "...", "url": "..."}],
   "podcasts": [{"name": "...", "sub": "...", "url": "..."}]}
"""
import html, json, os, re, time, urllib.parse, urllib.request, zlib

USER_CFG = '/etc/flip5/audio-sources.json'
UA = 'flip5-music/1.1 (+https://local)'

DEFAULT_RADIOS = [
    dict(name='CNR-3 音乐之声', sub='华语流行 · 央广官方广播', url='https://ngcdn001.cnr.cn/live/yyzs/index.m3u8'),
    dict(name='清晨音乐台', sub='华语轻流行 · 24h 在线', url='https://ls-hw.qtfm.cn/live/4915/64k.m3u8?format=aac'),
    dict(name='怀集音乐之声', sub='华语金曲 · 国粤语流行', url='https://ls-hw.qtfm.cn/live/4804/64k.m3u8?format=aac'),
    dict(name='台北流行音乐广播', sub='Pop Radio · 华语流行', url='http://202.39.43.67:1935/live/RA000080/chunklist.m3u8'),
    dict(name='AsiaFM 亚洲音乐台', sub='亚洲流行热歌', url='https://live.xmcdn.com/live/764/64.m3u8'),
    dict(name='891 线上音乐台', sub='高清 AAC · 综合音乐', url='https://live.fm891.net/192k.aac'),
    dict(name='古典音乐台 FM 97.7', sub='古典交响 · 室内乐', url='http://59.120.88.155:8000/live.mp3'),
    dict(name='SomaFM Groove Salad', sub='无广告 · 弛放电子 / 专注', url='https://ice2.somafm.com/groovesalad-128-aac'),
    dict(name='SomaFM Lush', sub='无广告 · 温柔人声电子', url='https://ice2.somafm.com/lush-128-aac'),
    dict(name='SomaFM Folk Forward', sub='无广告 · 独立民谣', url='https://ice2.somafm.com/folkfwd-128-aac'),
    dict(name='SomaFM Indie Pop', sub='无广告 · 独立流行摇滚', url='https://ice2.somafm.com/indiepop-128-aac'),
    dict(name='SomaFM Beat Blender', sub='无广告 · Deep House 律动', url='https://ice2.somafm.com/beatblender-128-aac'),
    dict(name='SomaFM Drone Zone', sub='无广告 · 助眠 / 环境音', url='https://ice2.somafm.com/dronezone-128-aac'),
    dict(name='Radio Swiss Pop', sub='瑞士国家台 · 无广告流行', url='https://stream.srg-ssr.ch/m/rsp/aacp_96'),
    dict(name='Radio Swiss Classic', sub='瑞士国家台 · 无广告古典', url='https://stream.srg-ssr.ch/m/rsc_de/aacp_96'),
    dict(name='Radio Swiss Jazz', sub='瑞士国家台 · 无广告爵士', url='https://stream.srg-ssr.ch/m/rsj/aacp_96'),
    dict(name='CNR-1 中国之声', sub='央广新闻 · 实时资讯', url='http://ngcdn002.cnr.cn/live/zgzs/index.m3u8'),
    dict(name='CRI 环球资讯', sub='国际新闻广播', url='http://sk.cri.cn/905.m3u8'),
]

DEFAULT_PODCASTS = [
    dict(name='故事FM', sub='亲历者自述 · 真实人物故事', url='https://feeds.storyfm.cn/storyfm.xml'),
    dict(name='商业就是这样', sub='第一财经 · 商业公司观察', url='https://www.ximalaya.com/album/46587439.xml'),
    dict(name='科技早知道', sub='硅谷前沿 · AI 与科技商业', url='https://feeds.fireside.fm/guiguzaozhidao/rss'),
    dict(name='声东击西', sub='全球视角 · 文化与社会', url='https://feeds.fireside.fm/shengdongjixi/rss'),
    dict(name='机核 GCORES', sub='游戏 · 电影与流行文化', url='https://alioss.gcores.com/feeds/apple_podcast_v1.xml'),
    dict(name='有关紧要', sub='当代社会 · 文化对谈', url='https://www.ximalaya.com/album/71532390.xml'),
    dict(name='东腔西调', sub='历史 · 文化与思想漫谈', url='https://www.ximalaya.com/album/41153937.xml'),
    dict(name='迟早更新', sub='科技 · 商业与人文思考', url='https://podcast.weareones.com/feed/audio.xml'),
    dict(name='日谈公园', sub='音乐 · 影视与生活对谈', url='https://www.ximalaya.com/album/5574153.xml'),
    dict(name='疯投圈', sub='创业 · 商业模式与投资', url='https://crazy.capital/feed'),
]

_EP_CACHE = {}  # url -> (ts, episodes)
_CACHE_TTL = 1800


def load_catalog():
    """Return (radios, podcasts), merging optional /etc/flip5/audio-sources.json."""
    radios = list(DEFAULT_RADIOS)
    podcasts = list(DEFAULT_PODCASTS)
    try:
        cfg = json.load(open(USER_CFG))
        if isinstance(cfg.get('radios'), list):
            seen = {r['url'] for r in radios}
            for x in cfg['radios']:
                if isinstance(x, dict) and x.get('name') and x.get('url') and x['url'] not in seen:
                    radios.insert(0, dict(name=str(x['name']), sub=str(x.get('sub') or '自定义电台'), url=str(x['url'])))
                    seen.add(x['url'])
        if isinstance(cfg.get('podcasts'), list):
            seen = {p['url'] for p in podcasts}
            for x in cfg['podcasts']:
                if isinstance(x, dict) and x.get('name') and x.get('url') and x['url'] not in seen:
                    podcasts.insert(0, dict(name=str(x['name']), sub=str(x.get('sub') or '自定义播客'), url=str(x['url'])))
                    seen.add(x['url'])
    except Exception:
        pass
    return radios, podcasts


def _http_get(url, timeout=8, max_bytes=450000):
    req = urllib.request.Request(url, headers={'User-Agent': UA, 'Accept-Encoding': 'gzip, identity'})
    with urllib.request.urlopen(req, timeout=timeout) as r:
        raw = r.read(max_bytes)
        if (r.headers.get('Content-Encoding') or '').lower() == 'gzip' or raw[:2] == b'\x1f\x8b':
            try:
                raw = zlib.decompressobj(16 + zlib.MAX_WBITS).decompress(raw, 1200000)
            except Exception:
                pass
        return raw


def _strip_tag(s):
    s = re.sub(r'^<!\[CDATA\[(.*)\]\]>$', r'\1', s.strip(), flags=re.S)
    s = re.sub(r'<[^>]+>', '', s)
    return ' '.join(html.unescape(s).split())


def _fmt_date(raw):
    m = re.search(r'(\d{1,2})\s+(Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)\s+(\d{4})', raw or '')
    if m:
        mon = {'Jan': 1, 'Feb': 2, 'Mar': 3, 'Apr': 4, 'May': 5, 'Jun': 6,
               'Jul': 7, 'Aug': 8, 'Sep': 9, 'Oct': 10, 'Nov': 11, 'Dec': 12}[m.group(2)]
        return '%02d-%02d' % (mon, int(m.group(1)))
    m2 = re.search(r'(\d{4})-(\d{2})-(\d{2})', raw or '')
    if m2:
        return '%s-%s' % (m2.group(2), m2.group(3))
    return ''


def _fmt_dur(raw):
    raw = (raw or '').strip()
    if not raw:
        return ''
    if raw.isdigit():
        sec = int(raw)
        h, m = divmod(sec // 60, 60)
        return '%d:%02d' % (h, m) if h else '%d min' % max(1, m)
    parts = [p for p in raw.split(':') if p.isdigit()]
    if len(parts) == 3:
        h, m = int(parts[0]), int(parts[1])
        return '%dh%02dm' % (h, m) if h else '%d min' % max(1, m)
    if len(parts) == 2:
        return '%d min' % max(1, int(parts[0]))
    return raw[:10]


def fetch_episodes(feed_url, limit=20, timeout=9):
    """Fetch latest podcast episodes from an official RSS feed (tolerant of truncated large feeds)."""
    now = time.monotonic()
    hit = _EP_CACHE.get(feed_url)
    if hit and now - hit[0] < _CACHE_TTL and hit[1]:
        return hit[1][:limit]
    raw = _http_get(feed_url, timeout=timeout, max_bytes=450000)
    text = raw.decode('utf-8', 'ignore')
    eps = []
    for m in re.finditer(r'<item\b[^>]*>(.*?)</item>', text, flags=re.S | re.I):
        blk = m.group(1)
        enc = re.search(r'<enclosure\b[^>]*\burl\s*=\s*[\'"]([^\'"]+)[\'"]', blk, flags=re.I)
        if not enc:
            continue
        au = html.unescape(enc.group(1)).strip()
        if not au.startswith(('http://', 'https://')):
            continue
        tm = re.search(r'<title\b[^>]*>(.*?)</title>', blk, flags=re.S | re.I)
        title = _strip_tag(tm.group(1)) if tm else 'Episode %d' % (len(eps) + 1)
        dm = re.search(r'<pubDate\b[^>]*>(.*?)</pubDate>', blk, flags=re.S | re.I)
        du = re.search(r'<itunes:duration\b[^>]*>(.*?)</itunes:duration>', blk, flags=re.S | re.I)
        eps.append(dict(
            title=title[:120],
            url=au,
            date=_fmt_date(_strip_tag(dm.group(1))) if dm else '',
            dur=_fmt_dur(_strip_tag(du.group(1))) if du else '',
        ))
        if len(eps) >= limit:
            break
    if eps:
        _EP_CACHE[feed_url] = (now, eps)
    return eps


def search_podcasts(query, limit=8, timeout=7):
    """Search public podcasts via keyless Apple iTunes Search API (CN storefront)."""
    q = (query or '').strip()
    if not q:
        return []
    u = 'https://itunes.apple.com/search?term=%s&media=podcast&entity=podcast&country=cn&limit=%d' % (
        urllib.parse.quote(q), limit)
    data = json.loads(_http_get(u, timeout=timeout, max_bytes=150000).decode('utf-8', 'ignore'))
    out = []
    seen = set()
    for x in data.get('results') or []:
        feed = (x.get('feedUrl') or '').strip()
        name = (x.get('collectionName') or '').strip()
        if not feed or not name or feed in seen:
            continue
        seen.add(feed)
        artist = (x.get('artistName') or '').strip()
        genre = (x.get('primaryGenreName') or '').strip()
        sub = ' · '.join(p for p in (artist, genre) if p)[:60] or '公开播客'
        out.append(dict(name=name[:60], sub=sub, url=feed))
    return out


if __name__ == '__main__':
    r, p = load_catalog()
    print(json.dumps(dict(radios=len(r), podcasts=len(p)), ensure_ascii=False))
