// SPDX-License-Identifier: GPL-2.0
/* Switches the camera picture path on. A restart undoes it. */
#include <linux/module.h>
#include <linux/of.h>
#include "dtbo.h"
static int __init ov_init(void)
{
	int id = 0, ret;

	if (!of_machine_is_compatible("samsung,b5q")) return -ENODEV;
	ret = of_overlay_fdt_apply(dtbo, dtbo_len, &id, NULL);
	if (ret) { pr_err("b5q-isp: overlay failed %d\n", ret); of_overlay_remove(&id); return ret; }
	__module_get(THIS_MODULE);
	pr_info("b5q-isp: overlay applied\n");
	return 0;
}
module_init(ov_init);
MODULE_DESCRIPTION("Samsung b5q camera overlay");
MODULE_LICENSE("GPL");
