// SPDX-License-Identifier: GPL-2.0
/* Describes the cover screen to the kernel. Load before msm. A restart undoes it. */
#include <linux/module.h>
#include <linux/of.h>
#include <linux/gpio/driver.h>
#include "dtbo.h"
/* The device tree holds the cover screen in reset (gpio 42 hog) from start-up; let go of it. */
static void free_reset(void)
{
	struct device_node *np = of_find_node_by_path("/soc@0/pinctrl@f100000");
	struct gpio_device *g = np ? gpio_device_find_by_fwnode(of_fwnode_handle(np)) : NULL;
	struct gpio_desc *d = g ? gpio_device_get_desc(g, 42) : NULL;

	if (!IS_ERR_OR_NULL(d)) gpiochip_free_own_desc(d);
	pr_info("b5q-cover: reset line %s\n", IS_ERR_OR_NULL(d) ? "not found" : "released");
	if (g) gpio_device_put(g);
	of_node_put(np);
}
static int __init ov_init(void)
{
	int id = 0, ret;

	if (!of_machine_is_compatible("samsung,b5q")) return -ENODEV;
	ret = of_overlay_fdt_apply(dtbo, dtbo_len, &id, NULL);
	if (ret) { pr_err("b5q-cover: overlay failed %d\n", ret); of_overlay_remove(&id); return ret; }
	free_reset();
	__module_get(THIS_MODULE);
	pr_info("b5q-cover: overlay applied\n");
	return 0;
}
module_init(ov_init);
MODULE_DESCRIPTION("Samsung b5q cover screen overlay");
MODULE_LICENSE("GPL");
