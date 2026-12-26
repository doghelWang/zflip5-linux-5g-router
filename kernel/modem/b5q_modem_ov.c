// SPDX-License-Identifier: GPL-2.0
/* Applies the b5q modem overlay. Not removable: a restart undoes it. */
#include <linux/module.h>
#include <linux/of.h>
#include <linux/of_platform.h>
#include "b5q-modem-dtbo.h"
static int __init b5q_modem_init(void)
{
	struct device_node *np;
	int id = 0, ret;

	if (!of_machine_is_compatible("samsung,b5q"))
		return -ENODEV;
	ret = of_overlay_fdt_apply(b5q_modem_dtbo, b5q_modem_dtbo_len, &id, NULL);
	if (ret) {
		pr_err("b5q-modem: overlay failed %d\n", ret);
		return ret;
	}
	__module_get(THIS_MODULE);
	np = of_find_node_by_path("/reserved-memory/rmtfs-region@d4a80000");
	if (!np || !of_platform_device_create(np, NULL, NULL))
		pr_err("b5q-modem: rmtfs memory device not created\n");
	of_node_put(np);
	pr_info("b5q-modem: overlay applied\n");
	return 0;
}
module_init(b5q_modem_init);
MODULE_DESCRIPTION("Samsung b5q modem overlay");
MODULE_LICENSE("GPL");
