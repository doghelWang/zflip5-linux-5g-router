# Firmware

Nothing here may be passed on, so this repository only says where to get it.

| For | Files | From | To |
|---|---|---|---|
| Mobile modem | `modem.*`, `modem_dtb.*`, `modem_pr/`, `modem*.jsn`, `ipa_fws.*` | partitions `modem` and `apnhlos` | copied by `flip5-modem` at its first start |
| Wi-Fi firmware | `amss.bin`, `m3.bin` | [linux-firmware](https://gitlab.com/kernel-firmware/linux-firmware), folder `ath11k/WCN6855/hw2.0/nfa765` | `/lib/firmware/ath11k/WCN6855/hw2.1/` |
| Wi-Fi channels | `regdb.bin` | linux-firmware, `ath11k/WCN6855/hw2.0` | same folder |
| Wi-Fi board data | `bdwlang.elf` | your phone, `/vendor/firmware/qca6490` | made into `board.bin`, see below |
| Bluetooth | `hpbtfw21.tlv`, `hpnv21*.b*` | your phone | `/lib/firmware/qca/` |
| Graphics | `a740_sqe.fw`, `gmu_gen70200.bin` | linux-firmware, `qcom` | `/lib/firmware/qcom/` |
| Graphics, signed part | `a740_zap.mbn` | your phone | `/lib/firmware/qcom/sm8550/samsung/b5q/` |

```
tools/make-wifi-board.py bdwlang.elf /lib/firmware/ath11k/WCN6855/hw2.1/board.bin
```

`ipa_fws` must come from `apnhlos`. The copy in the `modem` partition is signed with a test key, and the phone refuses it (error -22).
