// SPDX-License-Identifier: GPL-2.0
/* S2MPB03 camera power chip. Registers after Samsung's s2mpb03.c: LDO n at 2 + n, bit 7 = on, bits 5:0 = voltage. */
#include <linux/i2c.h>
#include <linux/module.h>
#include <linux/regmap.h>
#include <linux/regulator/driver.h>
#include <linux/regulator/of_regulator.h>
static const struct regulator_ops ops = {
	.list_voltage = regulator_list_voltage_linear, .map_voltage = regulator_map_voltage_linear,
	.get_voltage_sel = regulator_get_voltage_sel_regmap, .set_voltage_sel = regulator_set_voltage_sel_regmap,
	.is_enabled = regulator_is_enabled_regmap, .enable = regulator_enable_regmap, .disable = regulator_disable_regmap,
};
#define LDO(n, m, s) { .name = "ldo" #n, .of_match = "ldo" #n, .id = n, .ops = &ops, .type = REGULATOR_VOLTAGE, .owner = THIS_MODULE, \
	.min_uV = m, .uV_step = s, .n_voltages = 64, .vsel_reg = 2 + n, .vsel_mask = 0x3f, .enable_reg = 2 + n, .enable_mask = 0x80, .enable_time = 150, .ramp_delay = 12000 }
static const struct regulator_desc ldo[] = {
	LDO(1, 700000, 12500), LDO(2, 700000, 12500), LDO(3, 700000, 25000), LDO(4, 700000, 12500),
	LDO(5, 1800000, 25000), LDO(6, 1800000, 25000), LDO(7, 1800000, 25000),
};
static const struct regmap_config rc = { .reg_bits = 8, .val_bits = 8, .max_register = 0xb };
static int probe(struct i2c_client *c)
{
	struct regulator_config cfg = { .dev = &c->dev };
	struct regmap *map = devm_regmap_init_i2c(c, &rc);
	unsigned int id; int i, ret;

	if (IS_ERR(map)) return PTR_ERR(map);
	ret = regmap_read(map, 0, &id);
	if (ret) return dev_err_probe(&c->dev, ret, "no answer\n");
	/* the extra settings of Samsung's driver: no remote sense on 2, soft start on 5 and 6, discharge on 2 */
	regmap_update_bits(map, 0xa, 0x01, 0); regmap_update_bits(map, 0xb, 0xf0, 0); regmap_update_bits(map, 0xb, 0x02, 0x02);
	cfg.regmap = map;
	for (i = 0; i < ARRAY_SIZE(ldo); i++) {
		struct device_node *np = of_get_child_by_name(c->dev.of_node, ldo[i].name);
		struct regulator_dev *r;

		if (!np) continue;
		cfg.of_node = np; cfg.init_data = of_get_regulator_init_data(&c->dev, np, &ldo[i]);
		r = devm_regulator_register(&c->dev, &ldo[i], &cfg);
		of_node_put(np);
		if (IS_ERR(r)) return dev_err_probe(&c->dev, PTR_ERR(r), "%s\n", ldo[i].name);
	}
	dev_info(&c->dev, "camera power chip ready (id %02x)\n", id);
	return 0;
}
static const struct of_device_id m[] = { { .compatible = "b5q,s2mpb03" }, { } };
MODULE_DEVICE_TABLE(of, m);
static struct i2c_driver d = { .driver = { .name = "b5q-s2mpb03", .of_match_table = m }, .probe = probe };
module_i2c_driver(d);
MODULE_DESCRIPTION("S2MPB03 camera regulators"); MODULE_LICENSE("GPL");
