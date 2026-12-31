# Chinese keyboard

`flip5-pinyin` turns taps into Chinese for the keyboard of the outer screen. It works without a network, and what it learns stays on the phone in `/var/lib/flip5/pinyin`.

It uses two open-source engines:

- [libime](https://github.com/fcitx/libime) (from Fcitx 5) works out which letters the finger meant, because a finger often lands between two keys.
- [Rime](https://github.com/rime/librime) with the words of [rime-ice 雾凇拼音](https://github.com/iDvel/rime-ice) turns the letters, or nine-key digits, into Chinese.

Install with `sudo ./build.sh` on the phone (about 60 MB).

## Why two engines

Measured on the phone with 60 everyday sentences and 40 newer words (such as 预制菜, 社恐), typed without mistakes. "Right" means that the first suggestion was the wanted one.

| | sentences right | newer words right | time for a key |
|---|---|---|---|
| all letters, libime alone | 50 of 60 | 28 of 40 | 12.5 ms |
| all letters, both | 53 of 60 | 40 of 40 | 2.5 ms |
| nine keys, libime alone | 30 of 60 | 17 of 40 | 279 ms |
| nine keys, Rime | 34 of 60 | 35 of 40 | 2.7 ms |

When the simulated finger lands beside the middle of the keys, libime has to follow several readings, and a key takes about 0.1 s.

## Licences

`flip5-pinyin.cpp` and `build.sh`: MIT, like the rest of this repository. `t9f.schema.yaml` and `p26f.schema.yaml` follow the spelling rules of rime-ice and are GPL-3.0. The words of rime-ice are GPL-3.0; `build.sh` downloads them, they are not in this repository.
