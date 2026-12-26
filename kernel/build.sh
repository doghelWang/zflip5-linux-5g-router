#!/bin/bash
# Builds all extra kernel modules and small programs ON THE PHONE. usage: build.sh KERNEL_SOURCE [install]
# KERNEL_SOURCE = linux-7.3.5 with the configuration of the running kernel, after "make modules_prepare".
# Packages: gcc-14 make dtc xxd patch flex bison libssl-dev libelf-dev libdrm-dev libgbm-dev libegl-dev libgles-dev libqmi-glib-dev
set -e; K=$(readlink -f "${1:?usage: build.sh KERNEL_SOURCE [install]}"); H=$(cd "$(dirname "$0")" && pwd); O=$H/out; V=$(uname -r); CC=${CC:-gcc-14}
rm -rf $O; mkdir -p $O
mod() { make -s -C $K M=$1 CC=$CC KBUILD_MODPOST_WARN=1 modules > $1/build.log 2>&1 || { grep -iE "error" $1/build.log | head; echo "FAILED: $1"; exit 1; }; echo "ok: $(cd $1; ls *.ko 2>/dev/null | tr '\n' ' ')"; }
# overlay NAME SOURCE.c SOURCE.dtso HEADER VARIABLE
overlay() { mkdir -p $O/$1; cp $H/$2 $O/$1/; dtc -q -@ -I dts -O dtb -o $O/$1/o.dtbo $H/$3; xxd -i -n $5 $O/$1/o.dtbo > $O/$1/$4; echo "obj-m += $(basename $2 .c).o" > $O/$1/Makefile; mod $O/$1; }
simple() { mkdir -p $O/$1; cp $H/$2 $O/$1/; echo "obj-m += $(basename $2 .c).o" > $O/$1/Makefile; mod $O/$1; }
# --- mobile data path: the kernel's ipa driver with changes, under its own name
mkdir -p $O/t/drivers/net; cp -r $K/drivers/net/ipa $O/t/drivers/net/; find $O/t -name "*.o" -o -name "*.cmd" -o -name "*.ko" -o -name "*.mod*" | xargs -r rm -f
(cd $O/t && patch -s -p1 < $H/modem/0006-ipa-b5q.patch); mv $O/t/drivers/net/ipa $O/ipa; rm -r $O/t
sed -i 's/obj-$(CONFIG_QCOM_IPA)\t+=\tipa.o/obj-m += ipa_b5q.o/; s/^ipa-y/ipa_b5q-y/' $O/ipa/Makefile; sed -i 's/"qcom,sm8550-ipa"/"samsung,b5q-ipa"/' $O/ipa/ipa_main.c
python3 - $O/ipa/ipa_main.c <<'P'
import sys
p = sys.argv[1]; s = open(p).read(); a = 'module_platform_driver(ipa_driver);'
assert a in s
s = s.replace(a, '''/* The built-in "ipa" driver never binds on b5q; take over its name, which ModemManager relies on. */
static int __init b5q_ipa_init(void)
{
	struct device_driver *old = driver_find("ipa", &platform_bus_type);

	if (old)
		platform_driver_unregister(to_platform_driver(old));
	return platform_driver_register(&ipa_driver);
}
module_init(b5q_ipa_init);''')
open(p, 'w').write(s)
P
mod $O/ipa
overlay modem modem/b5q_modem_ov.c modem/b5q-modem.dtso b5q-modem-dtbo.h b5q_modem_dtbo
mkdir -p $O/softdog; cp $K/drivers/watchdog/softdog.c $O/softdog/; echo 'obj-m += softdog.o' > $O/softdog/Makefile; mod $O/softdog
# --- outer screen, graphics, power, extras
overlay cover cover/b5q_cover_ov.c cover/b5q-cover.dtso dtbo.h dtbo
simple panel cover/panel-samsung-s6e3fc5-b5q.c
overlay gpu gpu/b5q_gpu_ov.c gpu/b5q-gpu.dtso dtbo.h dtbo
simple dispvote power/b5q_dispvote.c
simple vibration vibration/b5q_vib.c
overlay hw hw/b5q_hw_ov.c hw/b5q-hw.dtso b5q-hw-dtbo.h b5q_hw_dtbo
# --- programs
$CC -O2 -o $O/flip5-touchd $H/touch/flip5-touchd.c && echo "ok: flip5-touchd"
$CC -O2 -shared -fPIC $H/modem/mm-fast.c -o $O/mm-fast.so $(pkg-config --cflags --libs gio-2.0 qmi-glib) -ldl && echo "ok: mm-fast.so"
[ "$2" = install ] || { echo "built in $O. Add the word install to put everything in place."; exit 0; }
[ $EUID = 0 ] || { echo "install needs root"; exit 1; }
X=/lib/modules/$V/extra; mkdir -p $X /usr/local/lib/flip5; find $O -name "*.ko" -exec cp {} $X/ \;; depmod -a; install -m 755 $O/flip5-touchd /usr/local/sbin/; install -m 644 $O/mm-fast.so /usr/local/lib/flip5/; echo "installed in $X"
