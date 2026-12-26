// SPDX-License-Identifier: GPL-2.0
/* Applies the b5q extras overlay. Not removable: a restart undoes it. */
#include <linux/module.h>
#include <linux/of.h>
#include <linux/of_platform.h>
#include <linux/platform_device.h>
#include "b5q-hw-dtbo.h"
static int __init torch_fix(void)
{
	struct device_node *np = of_find_node_by_path("/soc@0/spmi@c400000/pmic@1/led-controller@ee00");
	struct device_node *s; struct platform_device *p, *g = NULL;
	if (!np) return -ENODEV;
	for_each_child_of_node(np->parent, s)		/* a sibling that the PMIC core created has the right parent */
		if (s != np && (g = of_find_device_by_node(s))) break;
	of_node_put(s);
	if (!g) return -ENODEV;
	p = of_find_device_by_node(np);
	if (p) { put_device(&p->dev); of_device_unregister(p); }
	of_node_clear_flag(np, OF_POPULATED);
	p = of_platform_device_create(np, NULL, g->dev.parent);
	pr_info("b5q torch: parent %s created %d\n", dev_name(g->dev.parent), !!p);
	put_device(&g->dev); of_node_put(np);
	return 0;
}
static int __init b5q_hw_init(void)
{
	struct device_node *np;
	int id = 0, ret;

	if (!of_machine_is_compatible("samsung,b5q"))
		return -ENODEV;
	ret = of_overlay_fdt_apply(b5q_hw_dtbo, b5q_hw_dtbo_len, &id, NULL);
	if (ret) {
		pr_err("b5q-hw: overlay failed %d\n", ret);
		return ret;
	}
	__module_get(THIS_MODULE);
	np = of_find_node_by_path("/fold-sensors");
	if (!np || !of_platform_device_create(np, NULL, NULL))
		pr_info("b5q-hw: (already created?) fold sensor device not created\n");
	of_node_put(np);
	if (torch_fix())
		pr_warn("b5q-hw: no torch\n");
	pr_info("b5q-hw: overlay applied\n");
	return 0;
}
module_init(b5q_hw_init);
MODULE_DESCRIPTION("Samsung b5q extras overlay");
MODULE_LICENSE("GPL");
