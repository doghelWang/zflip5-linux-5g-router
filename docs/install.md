# Installation

Condensed from the steps that led to the running phone. Read [safety.md](safety.md) first. You need an unlocked bootloader, root in Android for the first part, and a computer with `adb` and Python 3.

## 1. Files from your phone, while Android still runs

Save the partitions named in [safety.md](safety.md) and the folders `/vendor/firmware` and `/vendor/etc` to your computer. They are gone after step 4.

## 2. Start image

From the releases of [postmarketOS_on_zflip5](https://github.com/Jerry-zirui/postmarketOS_on_zflip5) take `b5q-linux-7.3.5-p4-boot-components.tar.gz` and `...-modules.tar.gz`, check their SHA-256 sums and unpack them.

```
boot/make-image.sh boot-components ~/.ssh/id_ed25519.pub flip5.img
```

This puts in our `init`, your SSH key, and two corrections to the device tree (`boot/patch-dtb.py`). `flip5.img` holds your key, so do not share it.

## 3. Rescue system in `cache`

A small Alpine Linux in `/cache/pmos_root`, made in rooted Android:

```
tar -xzf alpine-minirootfs-3.21.*-aarch64.tar.gz -C /cache/pmos_root
chroot ... apk add dropbear dropbear-ssh openssh-sftp-server wpa_supplicant hostapd dnsmasq iw i2c-tools kmod iproute2 python3 e2fsprogs wireless-regdb
```

Then copy into it: the kernel modules (`/lib/modules/7.3.5-b5q-p4`, run `depmod`), `rescue/flip5-server`, `boot/flip5-usbswitch`, `flip5-netd`, `flip5-wifi` (all to `/usr/local/sbin`), the Wi-Fi files ([firmware.md](firmware.md)) and your public key (`/root/.ssh/authorized_keys`).

## 4. First start

Write `flip5.img` to `recovery`, read it back and compare the SHA-256 sum. Then `adb reboot recovery`. From now on the phone always starts this image.

Connect the USB cable. The computer gets a network card; the phone is `172.16.42.1`. As there is no Ubuntu yet, the rescue system answers: `ssh root@172.16.42.1` (or port 2022).

**From here on Android's data is erased:** create an ext4 file system named `flip5-root` on `userdata`, unpack [Ubuntu Base 24.04 arm64](https://cdimage.ubuntu.com/ubuntu-base/releases/24.04/release/) onto it, and run `tools/setup-ubuntu.sh` in the rescue system. Restart. After three failed starts the phone comes back to the rescue system by itself.

## 5. Modules and router, on the phone

```
make -C linux-7.3.5 modules_prepare        # source of the running kernel, with its configuration (/proc/config.gz)
sudo kernel/build.sh linux-7.3.5 install
sudo ./install.sh
```

Also needed in `/usr/local/bin`: [tqftpserv](https://github.com/linux-msm/tqftpserv) built from the current source (**not** Ubuntu's version, see [modem.md](modem.md)), and [sing-box](https://sing-box.sagernet.org).

Restart, wait a minute, then: `flip5-modem status`, `flip5-5g status`, `flip5-router status`, `flip5-router test`.

Switch on the outer screen and the other optional parts one at a time, with the phone next to you.

## Extras without instructions

`kernel/camera`, `flip5-camera`, `flip5-photo`, `flip5-sound`, `flip5-sensors`, `flip5-nfc`, `flip5-gps` and `patches/` are included as they are used, but need more parts (kernel media modules, audio topology, sensor service). See the comments in the files.
