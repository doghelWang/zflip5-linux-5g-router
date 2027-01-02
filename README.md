# Galaxy Z Flip 5 as a Linux 5G router

[中文说明](README.zh-CN.md)

Turns a Samsung Galaxy Z Flip 5 (Snapdragon 8 Gen 2, board `b5q`) from Android into a small always-on Linux server that shares its SIM card's 5G internet. A phone with a broken inner screen is enough: everything is operated on the **outer screen** or over SSH.

![Main page, Wi-Fi list, keyboard and QR code on the outer screen](docs/images/outer-screen.png)

*Drawn by the real program, with made-up names.*

## The new interface

![Home, quick settings, battery, calls, messages, music, Wi-Fi and more on the outer screen](docs/images/apps.png)

The outer screen now has the interface of a small phone, written in Rust: open apps as cards to swipe through, a row of apps that rises under the finger, quick settings, battery health, a page of its own for every app, a Chinese keyboard, and TV and radio from your own channel list. See [docs/outer-screen.md](docs/outer-screen.md). *Drawn by the real program, with made-up data.*

## What works

| | |
|---|---|
| **5G / 4G data** | Modem under mainline Linux 7.3, reconnects by itself; ready about 14 s after a start |
| **Hotspot** | Wi-Fi 6 on 2.4 GHz (older devices can join too), guests are kept apart from your home network, sleeps when nobody uses it |
| **Home Wi-Fi at the same time** | 2.4 and 5 GHz (1200 Mbit/s link, about 500 Mbit/s copied), joins in 1–2 s |
| **Outer screen** | Speeds, devices, battery, heat, hotspot switch, Wi-Fi list with keyboard, QR code for guests, turns with the phone |
| **Always on** | Battery kept at 75 or 90 %, shows its health and cycles, heat limits, freeze guard, rescue system, restarts by itself |
| **Power** | About 1 W with the screen dark and the hotspot on, about 6 h on battery in mixed use |
| **VoLTE / VoNR calls & SMS** | IMS SIP registration (AKAv1-MD5 + IPSec ESP + QMI NAS cell-ID PANI), two-way AMR-WB audio, redesigned SMS card/bubble UI, and optional sandboxed AI call answering with Telegram forwarding (off by default; only if `answer_agy` is switched on in `/etc/flip5/voice.json` do the words of a caller go to Google) |
| **Media apps** | YouTube dark mobile UI with background playback; Music app with YouTube Music, browsable/filterable offline cached library, 18 public radio streams, Chinese podcast RSS + search, and 26/9-key Chinese/English keyboard search |
| **Extras** | Graphics chip, sound, vibration, torch, sensors, ultrawide camera |

Not working: inner screen (not tried here), main and front camera, fingerprint reader.

## Before you start

> **This deletes Android and everything on the phone.** It needs an unlocked bootloader, which ends the warranty and switches Samsung Knox off for good. A mistake can make the phone unusable.

- It was made for and tested on **one** phone (SM-F731x). Partition numbers can differ on others. Check them, see [docs/safety.md](docs/safety.md).
- It is a careful record of a working system, not a one-click installer. The kernel modules, start image and Wi-Fi file were rebuilt from this repository and compared with the running phone; the whole installation was **not** repeated from zero.
- Charging, heat and radio use rules differ by country. The Wi-Fi country is set to `CN`; change it in `flip5-netd` and `flip5-router` if you are elsewhere.

## How to install

1. [Safety and backups](docs/safety.md): read this first
2. [Installation](docs/install.md): start image, rescue system, Ubuntu, modules
3. [Firmware](docs/firmware.md): which files to take from your own phone

## Using it

```
flip5-router status            hotspot name, password, devices
flip5-router name NAME         change the name      (password PW, idle MIN, proxy on|off, wifi6 on|off)
wifi-list                      networks nearby
wifi-add NAME                  join one (asks for the password)
flip5-5g status                mobile network and signal
flip5-power status             battery saver
flip5-cover size 85            page size on the outer screen in percent
```

Wi-Fi networks are chosen on the outer screen. Away from them the Wi-Fi radio rests, so the 2.4 GHz band is free for Bluetooth, and the 5G hotspot uses 5 GHz. Only if the outer screen and mobile data both stay dead for two minutes, the phone opens the network `Flip5-Setup` with a small page to choose one (`wifi-hotspot-password` shows its password). A computer on the USB cable always reaches it at `172.16.42.1`.

## How it works

- [The modem](docs/modem.md): why it stayed offline under Linux, and the fix
- [The outer screen](docs/outer-screen.md): the interface in Rust, how to build it
- [The router](docs/router.md): sharing 5G without NAT in the kernel
- [5 GHz Wi-Fi](docs/wifi-5ghz.md): the wrong board file
- [Screen, power and other findings](docs/hardware.md)

## Folders

| | |
|---|---|
| `boot/` | start image: init, device tree fixes, USB switch |
| `ui/` | interface of the outer screen, in Rust |
| `flip5d/` | background programs being moved from Python to Rust: data counter, temperature and battery history, battery saver. Build it, then install the one file as `flip5-usage`, `flip5-history`, `flip5-power` |
| `keyboard/` | Chinese keyboard: finds out what the finger meant, words from Rime |
| `kernel/` | extra modules and `build.sh` |
| `rootfs/` | programs and services for Ubuntu (modem/router, outer-screen controller, VoLTE/VoNR phone & AI answering, music/radio/podcast player) |
| `rescue/` | small rescue system |
| `tools/` | Wi-Fi board file, Ubuntu setup |
| `docs/` | instructions and findings |

## License

MIT, except the kernel parts and a few files based on GPL work: see [THIRD_PARTY.md](THIRD_PARTY.md). Big thanks to [Jerry-zirui](https://github.com/Jerry-zirui/postmarketOS_on_zflip5) for the mainline port this is built on.

Not connected with Samsung or Qualcomm. No warranty: you do this at your own risk.
