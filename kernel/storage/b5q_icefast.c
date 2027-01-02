// SPDX-License-Identifier: GPL-2.0
/* The storage of the SM8550 sends all data through the inline crypto engine (ICE), also without encryption.
 * The mainline driver leaves its clock at 19.2 MHz: 16 bytes a tick = 307 MB/s at most. This raises the clock. */
#include <linux/module.h>
#include <linux/clk.h>
#include <linux/of.h>
#include <linux/of_clk.h>
static unsigned long hz = 100000000;
module_param(hz, ulong, 0444);
static struct clk *c; static unsigned long old;
static int __init ice_init(void)
{
	struct device_node *np = of_find_compatible_node(NULL, NULL, "qcom,sm8550-inline-crypto-engine"); int r;
	if (!np) return -ENODEV;
	if (hz != 100000000 && hz != 201500000) { of_node_put(np); return -EINVAL; }
	c = of_clk_get(np, 0); of_node_put(np);
	if (IS_ERR(c)) return PTR_ERR(c);
	old = clk_get_rate(c); r = clk_set_rate(c, hz);
	pr_info("b5q_icefast: %lu -> %lu Hz (%d)\n", old, clk_get_rate(c), r);
	if (r) { clk_set_rate(c, old); clk_put(c); }
	return r;
}
static void __exit ice_exit(void) { clk_set_rate(c, old); pr_info("b5q_icefast: back to %lu Hz\n", clk_get_rate(c)); clk_put(c); }
module_init(ice_init); module_exit(ice_exit);
MODULE_LICENSE("GPL"); MODULE_DESCRIPTION("Faster inline crypto clock for the storage of the Galaxy Z Flip 5");
