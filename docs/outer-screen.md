# The outer screen

The outer screen has the interface of a small phone. It is drawn by two programs:

| | |
|---|---|
| `ui/` (Rust, installed as `/opt/flip5-ui/flip5-ui`) | Everything you see: home, quick settings, settings, battery, all app pages, TV. Own drawing on [tiny-skia](https://github.com/linebender/tiny-skia) and [cosmic-text](https://github.com/pop-os/cosmic-text), own icons, no Android code and no graphics chip needed |
| `flip5-cover` (Python) | The logic behind it: panel, brightness, power button, Wi-Fi, hotspot, calls. It starts the Rust program, sends it one JSON line when something changes, and gets one JSON line for every tap |

If the Rust program is missing or stops three times within five minutes, `flip5-cover` draws its own older pages. To keep the old pages on purpose, create `/etc/flip5/old-home`.

## Cards and gestures

Every app that was used stays on the home page as a card with its last picture. The idea of cards comes from the phones of around 2009; the drawing, icons and wallpaper here are our own.

| | |
|---|---|
| Swipe left or right on the home page | next card |
| Tap a card | opens the app again |
| Throw a card up | closes the app |
| Swipe up from the bottom, in an app | the app becomes a card |
| Pull up slowly from the bottom, in an app | a row of apps rises; slide to one and let go |
| Nine dots, or swipe up on an empty home page | all apps |
| Swipe down | quick settings |
| Swipe in from the left edge, or tap the name at the top | back |

A new message appears below the app, which becomes a little smaller for some seconds. A tap opens it, a swipe puts it away.

## Build

Needs Rust (built with 1.97), the fonts Inter and Noto Sans CJK, and `libmpv2` for the TV.

```
apt install fonts-inter fonts-noto-cjk libmpv2
cd ui
cargo build --release
install -D -m 755 target/release/flip5-ui /opt/flip5-ui/flip5-ui
flip5-page restart
```

To look at the pages on any Linux computer, without the phone: `mkdir shots; cargo run --release -- --shots shots`. The pictures use made-up data.

## TV

The TV app plays live streams with libmpv, as a user without rights over the phone (the owner of `/var/lib/flip5/tv`). No channels are included. Put your own list there:

```
/var/lib/flip5/tv/channels.m3u

#EXTM3U
#EXTINF:-1 group-title="News",Name of the channel
https://example.org/live.m3u8
```

Radio stations go into `/var/lib/flip5/tv/radio.m3u`, in the same form. The switch at the top changes between TV and Radio. Radio goes on when the screen is dark; it ends when you stop it, leave the app or start music.

Only add streams that you are allowed to watch. TV over the SIM card uses mobile data; the app shows a sign for it.

## Keyboard

Messages has a Chinese keyboard with all letters or nine keys, an English one, and signs. The program that knows the words is in [`keyboard/`](../keyboard/). Without it, the keyboard types letters only.

## YouTube

`flip5-ui --yt` shows the official YouTube site in Google Chrome. Chrome draws on an invisible screen (Xvfb), the picture is laid on the glass, and finger and letters go to Chrome through a pipe. It runs as an ordinary user, the owner of `/var/lib/flip5/youtube`; the icon appears when this folder and Chrome exist. YouTube may ask you to sign in before it plays. Nothing is done to get around that.

## Camera

`flip5-ui --cam` talks to the ultrawide camera directly: live picture, 1×, 2× and 4× zoom, self-timer, a tap on the picture sets the brightness for that place, and the photos that were taken. A fast photo has 3 megapixels and is saved in about half a second; in the dark up to four pictures are put together. With `13 MP` on, `flip5-photo` takes it with the whole sensor, about 3 seconds. In the dark the live picture runs at 15 pictures a second, because the light is collected for longer. The camera is off as soon as the app is left.

## What is not included

The pages for calls, messages, music, earphones, the assistant and the home guard are here, but the programs behind them are not. Their icons appear only when the program is installed.

## Numbers from the phone

While a finger is on the glass the fast cores keep a middle speed, so that a motion does not begin with late pictures. One picture takes about 2 to 5 ms on the processor, at up to 60 pictures a second while something moves. `ui/swipe.py` swipes through the pages in every direction with a made-up finger: 1,392 pictures, none more than 25 ms after the one before. When nothing moves, nothing is drawn. TV in 1080p runs at 25 pictures a second in software.

## Things learned

- The touch chip loses a finger for 6 to 9 ms during a tap. The rest of such a tap must not reach the page that appears next, so every page ignores new touches for 0.4 s after it comes up.
- The panel only shows a picture that arrives in one single write to `/dev/fb0`.
- Switching the panel off with `blank` while it runs leaves noise on the glass until a restart. A black picture and the panel command `0x28` work.
