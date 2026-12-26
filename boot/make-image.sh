#!/bin/bash
# Builds the start image. usage: make-image.sh FOLDER KEY.pub OUT.img
# FOLDER = unpacked "boot-components" of https://github.com/Jerry-zirui/postmarketOS_on_zflip5 (kernel, device tree, initramfs, mkbootimg_v2.py)
set -e; [ $# = 3 ] || { sed -n 2,3p "$0"; exit 1; }
C=$1; H=$(cd "$(dirname "$0")" && pwd); T=$(mktemp -d); trap 'rm -rf $T' EXIT; sh -n "$H/init"
python3 "$H/patch-dtb.py" "$C/sm8550-samsung-b5q_p4.dtb" $T/dtb
python3 "$H/repack-initramfs.py" "$C/initramfs_p5.cpio.gz" "$2" $T/ramdisk
python3 "$C/mkbootimg_v2.py" --kernel "$C/Image_p4" --dtb $T/dtb --ramdisk $T/ramdisk \
  --cmdline "console=tty0 fbcon=font:TER16x32 clk_ignore_unused pd_ignore_unused pcie_aspm=off initcall_blacklist=msg_init,of_platform_sync_state_init,icc_sync_state,regulator_init_complete panic=15 oops=panic log_buf_len=2M" -o "$3"
sha256sum "$3" 2>/dev/null || shasum -a 256 "$3"
