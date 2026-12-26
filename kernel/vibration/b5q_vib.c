// SPDX-License-Identifier: GPL-2.0
/*
 * Vibration motor of the Galaxy Z Flip 5: a linear motor driven by the MAX77705 chip, with its drive signal on
 * gpio 88 and its supply switch on gpio 18; drive signal from the "GP3" clock (resonance 205.0 Hz x 128, duty 50 % = rest). Shows up as a force-feedback device.
 */
#include <linux/bitops.h>
#include <linux/delay.h>
#include <linux/i2c.h>
#include <linux/input.h>
#include <linux/io.h>
#include <linux/mfd/max77693-common.h>
#include <linux/mfd/max77705-private.h>
#include <linux/module.h>
#include <linux/of.h>
#include <linux/regmap.h>
#include <linux/workqueue.h>
#define GP3 0x166000			/* branch, cmd, cfg, M, N, D */
#define PIN (0xf100000 + 88 * 0x1000)
#define PWR (0xf100000 + 18 * 0x1000)	/* motor supply switch, high = on */
#define XO 19200000
#define MCONFIG_ON (BIT(7) | BIT(6) | 2)	/* linear motor, enable, divide by 128 */
static unsigned int freq = 2050, ratio = 76;
module_param(freq, uint, 0644); MODULE_PARM_DESC(freq, "motor frequency, 0.1 Hz");
module_param(ratio, uint, 0444); MODULE_PARM_DESC(ratio, "strongest drive in percent (Samsung: 76)");
static struct input_dev *idev; static struct device *pmic; static struct regmap *map; static void __iomem *clk, *pin, *pwr; static u32 pin_was;
static u16 want; static bool on; static struct work_struct work; static struct delayed_work cut;

static void put(u32 v, int r) { writel(v, clk + r); (void)readl(clk + r); udelay(15); }	/* Samsung waits 15 us too */
static int dump(char *b, const struct kernel_param *k)
{
	int i, n = 0, hi = 0;

	if (!clk) return 0;
	for (i = 0; i < 6; i++) n += sysfs_emit_at(b, n, "%08x ", readl(clk + 4 * i));
	for (i = 0; i < 2000; i++) { hi += readl(pin + 4) & 1; udelay(1); }
	return n + sysfs_emit_at(b, n, "pin %08x high %d of 2000\n", readl(pin), hi);
}
static const struct kernel_param_ops dump_ops = { .get = dump };
module_param_cb(regs, &dump_ops, NULL, 0400);
static void drive(u16 mag)
{
	u32 n = XO / (clamp(freq, 1500u, 2500u) * 128 / 10), d2, i;	/* d2 = high time x 2 */

	d2 = n + n * mag / 65535 * min(ratio, 76u) / 100;
	put(1 | 2 << 12, 8);				/* crystal, divide by 1, M/N mode */
	put(1, 0xc); put(~(n - 1) & 0xffff, 0x10); put(~d2 & 0xffff, 0x14);
	put(readl(clk) | 1, 0);
	put(readl(clk + 4) | 1, 4);
	for (i = 0; i < 500 && readl(clk + 4) & 1; i++) udelay(1);
	if (i == 500) pr_warn("b5q-vib: clock did not take the new setting\n");
}
static void power(bool up) { writel(up ? BIT(1) : 0, pwr + 4); writel((readl(pwr) & ~(0xf << 2 | 3)) | BIT(9), pwr); }
static void quiet(void)
{
	if (!on) return;
	regmap_write(map, MAX77705_PMIC_REG_MCONFIG, 2);
	power(false);
	writel(readl(clk) & ~1, clk);
	writel((pin_was & ~(0xf << 2 | BIT(1))) | BIT(9), pin); writel(0, pin + 4);
	on = false;
}
static void work_fn(struct work_struct *w)
{
	u16 m = READ_ONCE(want);

	if (!m) { quiet(); return; }
	drive(m);
	if (on) return;
	writel((pin_was & ~(0xf << 2 | 3)) | 2 << 2, pin);	/* function 2 = gcc_gp3 */
	power(true); usleep_range(1000, 1500);
	if (regmap_write(map, MAX77705_PMIC_REG_MCONFIG, MCONFIG_ON)) pr_warn("b5q-vib: motor chip does not answer\n");
	on = true;
	mod_delayed_work(system_percpu_wq, &cut, 10 * HZ);
}
static void cut_fn(struct work_struct *w) { WRITE_ONCE(want, 0); schedule_work(&work); }	/* never longer than 10 s */
static int play(struct input_dev *d, void *data, struct ff_effect *e)
{
	WRITE_ONCE(want, max(e->u.rumble.strong_magnitude, e->u.rumble.weak_magnitude));
	schedule_work(&work);
	return 0;
}
static int __init vib_init(void)
{
	struct max77693_dev *m; int ret = -ENODEV; unsigned int v;

	if (!of_machine_is_compatible("samsung,b5q")) return -ENODEV;
	pmic = bus_find_device_by_name(&i2c_bus_type, NULL, "3-0066");
	if (!pmic || !pmic->driver || strcmp(pmic->driver->name, "max77705") || !(m = dev_get_drvdata(pmic))) goto e0;
	map = m->regmap;
	ret = regmap_read(map, MAX77705_PMIC_REG_MCONFIG, &v); if (ret) goto e0;
	clk = ioremap(GP3, 0x18); pin = ioremap(PIN, 8); pwr = ioremap(PWR, 8); ret = -ENOMEM; if (!clk || !pin || !pwr) goto e1;
	pin_was = readl(pin);
	pr_info("b5q-vib: motor setting %02x, pin %08x, clock %08x %08x\n", v, pin_was, readl(clk), readl(clk + 8));
	INIT_WORK(&work, work_fn); INIT_DELAYED_WORK(&cut, cut_fn);
	idev = input_allocate_device(); if (!idev) goto e1;
	idev->name = "Flip 5 vibration"; idev->id.bustype = BUS_I2C; idev->dev.parent = pmic;
	input_set_capability(idev, EV_FF, FF_RUMBLE);
	ret = input_ff_create_memless(idev, NULL, play); if (!ret) ret = input_register_device(idev);
	if (ret) { input_free_device(idev); goto e1; }
	return 0;
e1:	if (clk) iounmap(clk);
	if (pin) iounmap(pin);
	if (pwr) iounmap(pwr);
e0:	if (pmic) put_device(pmic);
	return ret;
}
static void __exit vib_exit(void)
{
	input_unregister_device(idev); cancel_delayed_work_sync(&cut); cancel_work_sync(&work); quiet();
	writel(pin_was, pin); iounmap(clk); iounmap(pin); iounmap(pwr); put_device(pmic);
}
module_init(vib_init); module_exit(vib_exit);
MODULE_DESCRIPTION("Samsung b5q vibration motor"); MODULE_LICENSE("GPL");
