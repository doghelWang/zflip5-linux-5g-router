# Licenses and credits

Everything in this repository is **MIT** (see `LICENSE`), except the parts below. They are based on work under the GPL, or are parts of the Linux kernel, and must keep that license.

| Files | License | Based on |
|---|---|---|
| `kernel/**/*.c`, `kernel/**/*.dtso`, `kernel/**/*.patch` (not `kernel/modem/mm-fast.c`) | GPL-2.0-only | Linux kernel |
| `kernel/cover/panel-samsung-s6e3fc5-b5q.c`, `kernel/touch/flip5-touchd.c` | GPL-2.0-only | drivers of [postmarketOS_on_zflip5](https://github.com/Jerry-zirui/postmarketOS_on_zflip5), Copyright (C) 2026 Jerry-zirui |
| `kernel/modem/0006-ipa-b5q.patch` | GPL-2.0-only | the kernel's `ipa` driver, with changes first made for the Xiaomi 13 ("fuxi") mainline port by ilovecnxx, adapted here |
| `boot/init` | GPL-3.0-only | init of [postmarketOS_on_zflip5](https://github.com/Jerry-zirui/postmarketOS_on_zflip5), Copyright (C) 2026 Jerry-zirui |
| `patches/hexagonrpc-samsung-b5q.patch` | GPL-3.0-or-later | [hexagonrpc](https://github.com/linux-msm/hexagonrpc) |

The Chinese keyboard (`keyboard/`) uses [libime](https://github.com/fcitx/libime) (LGPL-2.1-or-later), [librime](https://github.com/rime/librime) (BSD-3-Clause) and the words of [rime-ice](https://github.com/iDvel/rime-ice) (GPL-3.0). `build.sh` downloads them. The two `.schema.yaml` files follow the spelling rules of rime-ice and are GPL-3.0.

Full texts: `LICENSES/`.

**This project would not exist without [postmarketOS_on_zflip5](https://github.com/Jerry-zirui/postmarketOS_on_zflip5) by Jerry-zirui**: the mainline kernel, its device tree and the first start on this phone are that project's work. Its files are not copied here; you download them from there.

The way to make 5 GHz Wi-Fi work (the `nfa765` firmware together with the phone's own board file) was found through the Solana Saga port in [omamobile](https://github.com/omamobile/omamobile).

No firmware is included. Files from Samsung and Qualcomm belong to them: take them from your own phone.
