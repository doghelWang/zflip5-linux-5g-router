# 5 GHz Wi-Fi

**Problem:** 2.4 GHz worked, 5 GHz networks were visible, but joining always ended in `authentication ... timed out`.

**Cause:** the chip (WCN6855) needs a *board file* that describes the antennas and amplifiers around it. The common files in linux-firmware are for laptop cards. With a laptop's file the phone hears 5 GHz but is not heard.

The phone's own file is `/vendor/firmware/qca6490/bdwlang.elf`. It works only with the right firmware:

| Firmware | with the phone's own board file |
|---|---|
| linux-firmware, standard (`WLAN.HSP.1.1-03125`) | chip does not start |
| Samsung's `amss20.bin` (`WLAN.HSP.2.0`) | crashes after about 3 s |
| linux-firmware, **`nfa765`** (`WLAN.HSP.1.1-05305`) | **works** |

| | before | after |
|---|---|---|
| 5 GHz | cannot join | 1200 Mbit/s link, 470–600 Mbit/s copied |
| 2.4 GHz link | about 100 Mbit/s | 287 Mbit/s |
| Networks found | 7 | 31 |

Details:

- **Which file?** Chips with `chip_id 0x12` use the files with a `g` (`bdwlang`). There is also `bdwlang.elf.qorvo`; the phone's `dtbo` names it only for hardware revision 2, an early prototype.
- **MAC address.** The file holds none (Android sends it separately). `tools/make-wifi-board.py` writes one at offset `0x0e` of the data and corrects the checksum at `0x0a`: all 16-bit words together must give `0xffff` by XOR.
- **Do not be fooled.** If the firmware crashes, ath11k quietly loads the files again. Look for `firmware crashed` in `dmesg` before you believe a test.

The same chip sits in many phones of that time, so this may help others too.
