#!/bin/sh
# Prepares Ubuntu Base 24.04 for its first start. Run in the rescue system, with the new system unpacked in the folder you name.
# usage: setup-ubuntu.sh /mnt/u [mirror]      condensed from the original installation; read it before you run it
set -e; U=${1:?folder of the new system}; M=${2:-http://ports.ubuntu.com/ubuntu-ports/}; [ -x $U/usr/bin/apt-get ] || { echo "no Ubuntu in $U"; exit 1; }
for m in proc sys dev; do grep -q " $U/$m " /proc/mounts || mount --rbind /$m $U/$m; done; grep -q " $U/run " /proc/mounts || mount -t tmpfs tmpfs $U/run
cp /etc/resolv.conf $U/etc/resolv.conf
printf 'Types: deb\nURIs: %s\nSuites: noble noble-updates noble-security\nComponents: main universe\nSigned-By: /usr/share/keyrings/ubuntu-archive-keyring.gpg\n' "$M" > $U/etc/apt/sources.list.d/ubuntu.sources
printf '#!/bin/sh\nexit 101\n' > $U/usr/sbin/policy-rc.d; chmod 755 $U/usr/sbin/policy-rc.d
echo flip5 > $U/etc/hostname; printf '127.0.0.1 localhost flip5\n::1 localhost\n' > $U/etc/hosts
R() { chroot $U /usr/bin/env -i HOME=/root PATH=/usr/sbin:/usr/bin:/sbin:/bin DEBIAN_FRONTEND=noninteractive LC_ALL=C.UTF-8 sh -c "$1"; }
R 'apt-get update -q && apt-get install -yq ca-certificates systemd systemd-sysv udev kmod dbus openssh-server python3 wpasupplicant hostapd dnsmasq-base iw i2c-tools wireless-regdb iproute2 iputils-ping udhcpc avahi-daemon chrony curl nano sudo tzdata e2fsprogs rsync git rfkill'
mkdir -p $U/mnt/cache $U/ctl $U/etc/flip5 $U/root/.ssh $U/usr/lib/modules $U/usr/lib/firmware $U/usr/share/udhcpc
cp -a /lib/modules/7.3.5-b5q-p4 $U/usr/lib/modules/; cp -a /lib/firmware/ath11k $U/usr/lib/firmware/; cp /lib/firmware/regulatory.db* $U/usr/lib/firmware/ 2>/dev/null || true
[ -d /etc/flip5 ] && cp -a /etc/flip5/. $U/etc/flip5/; cp /usr/share/udhcpc/default.script $U/usr/share/udhcpc/default.script
cp /root/.ssh/authorized_keys $U/root/.ssh/; chmod 700 $U/etc/flip5 $U/root/.ssh; chmod 600 $U/root/.ssh/authorized_keys
printf 'LABEL=flip5-root / ext4 noatime,errors=remount-ro 0 1\n/dev/sda29 /mnt/cache ext4 noatime,nofail 0 0\n' > $U/etc/fstab
printf 'PasswordAuthentication no\nKbdInteractiveAuthentication no\nPermitRootLogin prohibit-password\nUseDNS no\n' > $U/etc/ssh/sshd_config.d/10-flip5.conf
mkdir -p $U/etc/systemd/logind.conf.d; printf '[Login]\nHandlePowerKey=ignore\nHandlePowerKeyLongPress=ignore\nHandleSuspendKey=ignore\nHandleLidSwitch=ignore\nIdleAction=ignore\n' > $U/etc/systemd/logind.conf.d/server.conf
# only what is needed to reach the phone again; ./install.sh adds the rest
H=$(cd "$(dirname "$0")/.." && pwd)
for f in flip5-netd flip5-wifi flip5-net-prep flip5-guard to-rescue; do install -m 755 $H/rootfs/usr/local/sbin/$f $U/usr/local/sbin/; done
for f in flip5-netd flip5-guard flip5-usbdhcp; do cp $H/rootfs/etc/systemd/system/$f.service $U/etc/systemd/system/; done
cp $H/rootfs/etc/modules-load.d/flip5.conf $U/etc/modules-load.d/; cp $H/rootfs/etc/modprobe.d/flip5*.conf $U/etc/modprobe.d/
R 'depmod -a 7.3.5-b5q-p4; for n in status list add remove on off hotspot-password; do ln -sf flip5-wifi /usr/local/sbin/wifi-$n; done
systemctl disable wpa_supplicant hostapd dnsmasq systemd-networkd ssh.socket 2>/dev/null; systemctl mask sleep.target suspend.target hibernate.target hybrid-sleep.target systemd-networkd-wait-online.service hostapd.service wpa_supplicant.service
systemctl enable ssh.service avahi-daemon chrony flip5-netd flip5-guard flip5-usbdhcp; systemctl set-default multi-user.target; rm -f /etc/ssh/ssh_host_*; ssh-keygen -A; rm -f /usr/sbin/policy-rc.d /etc/machine-id; systemd-machine-id-setup; sshd -t && echo SSH-OK'
sync; echo "done. Restart the phone."
