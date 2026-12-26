// SPDX-License-Identifier: GPL-2.0
/* The bootloader leaves the display block on and no driver owns it here. Keeps a small memory and rail vote for it,
 * so that releasing the boot votes cannot starve it. rmmod drops the votes. */
#include <linux/module.h>
#include <linux/of.h>
#include <linux/of_platform.h>
#include <linux/platform_device.h>
#include <linux/interconnect.h>
#include <linux/pm_domain.h>
#include <linux/pm_runtime.h>
static uint avg = 200000, peak = 1600000, corner = 128;	/* kB/s, kB/s, SVS */
module_param(avg, uint, 0444); module_param(peak, uint, 0444); module_param(corner, uint, 0444);
static struct icc_path *path; static struct platform_device *mdss, *mdp;
static int __init dv_init(void)
{
	struct device_node *np = of_find_node_by_path("/soc@0/display-subsystem@ae00000"), *c; int ret;

	if (!np) return -ENODEV;
	mdss = of_find_device_by_node(np);
	c = of_get_child_by_name(np, "display-controller");
	of_node_put(np);
	if (!mdss || !c) { of_node_put(c); if (mdss) put_device(&mdss->dev); return -ENODEV; }
	path = of_icc_get(&mdss->dev, "mdp0-mem");
	if (IS_ERR(path)) { ret = PTR_ERR(path); of_node_put(c); put_device(&mdss->dev); return ret; }
	ret = icc_set_bw(path, avg, peak);
	mdp = platform_device_alloc("b5q-dispvote", -1);
	if (mdp) {
		mdp->dev.of_node = c;
		ret = platform_device_add(mdp);
		if (!ret) ret = dev_pm_domain_attach(&mdp->dev, PD_FLAG_ATTACH_POWER_ON);
		mdp->dev.of_node = NULL;	/* only borrowed for the rail lookup; the real display driver must not match this device */
		if (!ret) { pm_runtime_enable(&mdp->dev); ret = pm_runtime_resume_and_get(&mdp->dev); }
		if (!ret) ret = dev_pm_genpd_set_performance_state(&mdp->dev, corner);
	}
	pr_info("b5q-dispvote: memory %u/%u kB/s, corner %u, ret %d\n", avg, peak, corner, ret);
	__module_get(THIS_MODULE);	/* stays until restart */
	return 0;
}
module_init(dv_init);
MODULE_DESCRIPTION("Samsung b5q display votes");
MODULE_LICENSE("GPL");
