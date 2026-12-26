#!/bin/bash
# Installs the router part on Ubuntu 24.04 running on the phone. usage (root, in this folder): ./install.sh
# Needs: kernel modules (kernel/build.sh ... install) and the phone's own firmware (docs/firmware.md). Run it again after an update; your settings stay.
set -e; [ $EUID = 0 ] || { echo "please run as root"; exit 1; }; cd "$(dirname "$0")"
[ -e /proc/device-tree/compatible ] && tr '\0' '\n' < /proc/device-tree/compatible | grep -qx samsung,b5q || { echo "This is not a Galaxy Z Flip 5 with the mainline kernel. Stopping."; exit 1; }
export DEBIAN_FRONTEND=noninteractive
apt-get install -y wpasupplicant hostapd dnsmasq-base iw i2c-tools iproute2 udhcpc avahi-daemon chrony curl python3 python3-cairo python3-gi gir1.2-pango-1.0 fonts-lato fonts-noto-cjk fonts-dejavu-core qrencode modemmanager libqmi-utils qrtr-tools rmtfs bluez rfkill
command -v sing-box >/dev/null || echo "NOTE: sing-box is missing. Get it from https://sing-box.sagernet.org ; the hotspot has no internet without it."
command -v tqftpserv >/dev/null && [ -x /usr/local/bin/tqftpserv ] || echo "NOTE: build the current https://github.com/linux-msm/tqftpserv into /usr/local/bin. The one in Ubuntu 24.04 keeps the modem offline (docs/modem.md)."
cp -r rootfs/usr rootfs/etc /; chmod 755 /usr/local/sbin/flip5-* /usr/local/sbin/to-rescue; mkdir -p -m 700 /etc/flip5; mkdir -p /ctl /mnt/cache /root/flip5 /var/lib/flip5
for n in wifi-status wifi-list wifi-add wifi-remove wifi-on wifi-off wifi-hotspot-password; do ln -sf flip5-wifi /usr/local/sbin/$n; done
[ -e /etc/flip5/cover.json ] || cp examples/cover.json /etc/flip5/cover.json
systemctl daemon-reload
systemctl disable --now tqftpserv rmtfs protection-domain-mapper pd-mapper dnsmasq hostapd wpa_supplicant systemd-networkd NetworkManager 2>/dev/null || true
systemctl mask hostapd wpa_supplicant systemd-networkd-wait-online sleep.target suspend.target hibernate.target hybrid-sleep.target >/dev/null 2>&1 || true
systemctl enable flip5-feed flip5-guard flip5-netd flip5-usbdhcp flip5-modem flip5-modem-stable.timer flip5-5g flip5-router flip5-usage flip5-power flip5-clock ModemManager chrony avahi-daemon
echo; echo "Router installed. Optional, one at a time, with the phone next to you:"
echo "  systemctl enable flip5-cover                                     outer screen"
echo "  systemctl enable flip5-lowpower flip5-lowpower-stable.timer      1.4 -> 1.1 W when idle"
echo "  systemctl enable flip5-hw flip5-hw-stable.timer                  vibration, torch, NFC, fold sensor"
echo "  systemctl enable flip5-gpu flip5-gpu-stable.timer                graphics chip"
echo "Then restart. Hotspot name and password: flip5-router status"
