// SPDX-License-Identifier: GPL-2.0-only
/*
 * Samsung S6E3FC5 (AMB338EH01) 3.4" 720x748 60 Hz command-mode AMOLED, the cover screen of the Galaxy Z Flip 5.
 * Commands follow Samsung's B5_S6E3FC5_AMB338EH01.dat for panel id 800005. No DSC.
 * Structure follows panel-samsung-s6e3fac-b5q.c, Copyright (C) 2026 Jerry-zirui.
 */
#include <linux/backlight.h>
#include <linux/delay.h>
#include <linux/gpio/consumer.h>
#include <linux/module.h>
#include <linux/of.h>
#include <linux/regulator/consumer.h>
#include <linux/workqueue.h>
#include <drm/drm_mipi_dsi.h>
#include <drm/drm_modes.h>
#include <drm/drm_panel.h>
#include <drm/drm_probe_helper.h>

struct cover {
	struct drm_panel panel;
	struct mipi_dsi_device *dsi;
	struct gpio_desc *reset;
	struct regulator_bulk_data *supplies;
	bool prepared;
	struct delayed_work on_work;
};
static const struct regulator_bulk_data cover_supplies[] = { { .supply = "vdd3" }, { .supply = "vci" }, { .supply = "vddr" } };
#define to_cover(p) container_of(p, struct cover, panel)
#define W(...) mipi_dsi_dcs_write_seq_multi(&c, __VA_ARGS__)
#define KEY1(on) W(0xF0, (on) ? 0x5A : 0xA5, (on) ? 0x5A : 0xA5)
#define KEY2(on) W(0xFC, (on) ? 0x5A : 0xA5, (on) ? 0x5A : 0xA5)

static int cover_brightness(struct cover *s, u16 br)
{
	struct mipi_dsi_multi_context c = { .dsi = s->dsi };
	u8 cmd[3] = { 0x51, br >> 8, br & 0xff };

	KEY1(1);
	W(0x60, 0x18, 0x00);
	W(0x53, 0x28);
	mipi_dsi_dcs_write_buffer_multi(&c, cmd, sizeof(cmd));
	W(0xB0, 0x00, 0x10, 0x6B);
	W(0x6B, 0x4E, 0xFF, 0x00, 0xF0, 0x17, 0x02, 0xF0, 0x0C);
	W(0xF7, 0x0F);
	KEY1(0);
	return c.accum_err;
}

static int cover_on(struct cover *s)
{
	struct mipi_dsi_multi_context c = { .dsi = s->dsi };
	u8 id[3] = { 0 };

	mipi_dsi_dcs_read_multi(&c, 0xDA, &id[0], 1);
	mipi_dsi_dcs_read_multi(&c, 0xDB, &id[1], 1);
	mipi_dsi_dcs_read_multi(&c, 0xDC, &id[2], 1);
	dev_info(&s->dsi->dev, "panel id %02x%02x%02x, read %d\n", id[0], id[1], id[2], c.accum_err);
	c.accum_err = 0;	/* a failed read is not fatal */

	W(0x9F, 0xA5, 0xA5); KEY1(1); W(0xF1, 0x5A, 0x5A); KEY2(1);
	mipi_dsi_dcs_exit_sleep_mode_multi(&c);
	mipi_dsi_msleep(&c, 90);
	/* tearing signal */
	KEY1(1); mipi_dsi_dcs_set_tear_on_multi(&c, MIPI_DSI_DCS_TEAR_MODE_VBLANK); KEY1(0);
	/* page address */
	W(0x2A, 0x00, 0x00, 0x02, 0xCF);
	W(0x2B, 0x00, 0x00, 0x02, 0xEB);
	/* FFC set 0, 951 Mbps */
	KEY1(1); KEY2(1);
	W(0xB0, 0x00, 0x52, 0xC5); W(0xC5, 0x5D, 0xBF);
	W(0xB0, 0x00, 0x36, 0xC5); W(0xC5, 0x11, 0x10, 0x50, 0x05);
	W(0xF7, 0x0F); KEY1(0); KEY2(0);
	/* ERR_FG */
	KEY1(1); W(0xE5, 0x05); W(0xED, 0x04); KEY1(0);
	/* ACL */
	KEY1(1); W(0xF7, 0x0F); W(0xB0, 0x00, 0x3F, 0x66);
	W(0x66, 0x50, 0x50, 0x15, 0x55, 0x55, 0x55, 0x08, 0xF1, 0xC6, 0x48, 0x10, 0x00, 0x26, 0x49, 0x63, 0x01, 0x20, 0x10, 0xFF);
	KEY1(0);
	/* DSC step is empty on this panel */
	W(0x9F, 0xA5, 0xA5); W(0x9F, 0x5A, 0x5A);
	/* ASWIRE pulse off */
	KEY1(1); W(0xB0, 0x00, 0x0A, 0xB5); W(0xB5, 0x00); W(0xF7, 0x0F); KEY1(0);
	/* display setting */
	KEY1(1); W(0x8F, 0x00, 0x08); W(0xF7, 0x0F); KEY1(0);
	/* touch sync, revision D and later */
	KEY1(1); W(0xB0, 0x00, 0x05, 0xF2); W(0xF2, 0xD0); W(0xB0, 0x00, 0x35, 0xB9); W(0xB9, 0x05);
	W(0xB0, 0x00, 0x48, 0xB9); W(0xB9, 0x02, 0xF7, 0x03, 0x47); W(0xF7, 0x0F); KEY1(0);
	/* PCL */
	KEY1(1); W(0xB0, 0x00, 0x1E, 0x6B); W(0x6B, 0x60); W(0xB0, 0x00, 0x22, 0x6B); W(0x6B, 0x60); W(0xF7, 0x0F); KEY1(0);
	/* no smooth change for the first frame */
	KEY1(1); W(0xB0, 0x00, 0x10, 0x66); W(0x66, 0x01); KEY1(0);
	/* ACL off, ELVSS for 25 C */
	KEY1(1); W(0x55, 0x00); W(0xB0, 0x00, 0x01, 0xB5); W(0xB5, 0x19); KEY1(0);
	if (c.accum_err) return c.accum_err;
	c.accum_err = cover_brightness(s, s->panel.backlight->props.brightness);
	mipi_dsi_msleep(&c, 30);
	W(0x9F, 0x5A, 0x5A); KEY1(0); W(0xF1, 0xA5, 0xA5); KEY2(0);
	return c.accum_err;
}

static int cover_unprepare(struct drm_panel *panel)
{
	struct cover *s = to_cover(panel);

	s->prepared = false;
	gpiod_set_value_cansleep(s->reset, 1);
	usleep_range(2000, 3000);
	return regulator_bulk_disable(ARRAY_SIZE(cover_supplies), s->supplies);
}

static int cover_prepare(struct drm_panel *panel)
{
	struct cover *s = to_cover(panel);
	int ret = regulator_bulk_enable(ARRAY_SIZE(cover_supplies), s->supplies);

	if (ret) return ret;
	msleep(20);
	gpiod_set_value_cansleep(s->reset, 1);
	usleep_range(5000, 6000);
	gpiod_set_value_cansleep(s->reset, 0);
	usleep_range(12000, 13000);
	ret = cover_on(s);
	if (ret) { dev_err(&s->dsi->dev, "start failed: %d\n", ret); cover_unprepare(panel); return ret; }
	s->prepared = true;
	return 0;
}

/*
 * The panel keeps its picture memory compressed. Switched on over random memory, its decoder locks up and shows
 * noise until the next off/on, so the first frames go in first (Samsung: "delayed-display-on").
 */
static void cover_on_work(struct work_struct *work)
{
	struct cover *s = container_of(to_delayed_work(work), struct cover, on_work);
	struct mipi_dsi_multi_context c = { .dsi = s->dsi };

	if (!s->prepared) return;
	W(0x9F, 0xA5, 0xA5); KEY1(1); KEY2(1);
	mipi_dsi_dcs_set_display_on_multi(&c);
	mipi_dsi_msleep(&c, 30);
	W(0xB0, 0x00, 0x10, 0x66); W(0x66, 0x0F);
	W(0x9F, 0x5A, 0x5A); KEY1(0); KEY2(0);
	if (c.accum_err) dev_err(&s->dsi->dev, "switch-on failed: %d\n", c.accum_err);
}
static int cover_enable(struct drm_panel *panel)
{
	schedule_delayed_work(&to_cover(panel)->on_work, msecs_to_jiffies(200));
	return 0;
}

static int cover_disable(struct drm_panel *panel)
{
	struct mipi_dsi_multi_context c = { .dsi = to_cover(panel)->dsi };

	cancel_delayed_work_sync(&to_cover(panel)->on_work);
	W(0x9F, 0xA5, 0xA5); KEY1(1);
	W(0x28, 0x00); mipi_dsi_msleep(&c, 20);
	W(0x10, 0x00); mipi_dsi_msleep(&c, 120);
	KEY1(0); W(0x9F, 0x5A, 0x5A);
	return c.accum_err;
}

/* Blanking is chosen so that msm runs the link at 951 Mbps per lane, as FFC set 0 expects. */
static const struct drm_display_mode cover_mode = {
	.clock = 1020 * 2590 * 60 / 1000,
	.hdisplay = 720, .hsync_start = 820, .hsync_end = 920, .htotal = 1020,
	.vdisplay = 748, .vsync_start = 748 + 1642, .vsync_end = 748 + 1742, .vtotal = 2590,
	.width_mm = 59, .height_mm = 62,
};
static int cover_get_modes(struct drm_panel *panel, struct drm_connector *con)
{
	return drm_connector_helper_get_modes_fixed(con, &cover_mode);
}
static const struct drm_panel_funcs cover_funcs = {
	.prepare = cover_prepare, .enable = cover_enable, .disable = cover_disable, .unprepare = cover_unprepare, .get_modes = cover_get_modes,
};

static int cover_bl(struct backlight_device *bl)
{
	struct cover *s = bl_get_data(bl);

	return s->prepared ? cover_brightness(s, backlight_get_brightness(bl)) : 0;
}
/* Diagnostics, root only: "w 51 02 00" sends bytes, "r 0a 1" asks for bytes, "l"/"h" picks low-power or high-speed sending. */
static char dbg_out[512];
static ssize_t dbg_show(struct device *d, struct device_attribute *a, char *b) { return sysfs_emit(b, "%s", dbg_out); }
static ssize_t dbg_store(struct device *d, struct device_attribute *a, const char *b, size_t n)
{
	struct cover *s = mipi_dsi_get_drvdata(to_mipi_dsi_device(d));
	u8 buf[64] = { 0 }; int k = 0, off = 0, ret, x, i, l;
	const char *q = b + 1;

	if (!s->prepared) return -ENODEV;
	if (b[0] == 'l') { s->dsi->mode_flags |= MIPI_DSI_MODE_LPM; return n; }
	if (b[0] == 'h') { s->dsi->mode_flags &= ~MIPI_DSI_MODE_LPM; return n; }
	while (k < 64 && sscanf(q, "%x%n", &x, &off) == 1) { buf[k++] = x; q += off; }
	if (b[0] == 'w' && k) { ret = mipi_dsi_dcs_write_buffer(s->dsi, buf, k); return ret < 0 ? ret : n; }
	if (b[0] == 'r' && k == 2) {
		u8 cmd = buf[0]; int want = min_t(int, buf[1], 60);

		mipi_dsi_set_maximum_return_packet_size(s->dsi, want);
		ret = mipi_dsi_dcs_read(s->dsi, cmd, buf, want);
		l = scnprintf(dbg_out, sizeof(dbg_out), "%02x: ret %d:", cmd, ret);
		for (i = 0; i < ret; i++) l += scnprintf(dbg_out + l, sizeof(dbg_out) - l, " %02x", buf[i]);
		scnprintf(dbg_out + l, sizeof(dbg_out) - l, "\n");
		return n;
	}
	return -EINVAL;
}
static DEVICE_ATTR(dbg, 0600, dbg_show, dbg_store);
static struct attribute *cover_attrs[] = { &dev_attr_dbg.attr, NULL };
ATTRIBUTE_GROUPS(cover);
static const struct backlight_ops cover_bl_ops = { .update_status = cover_bl };

static int cover_probe(struct mipi_dsi_device *dsi)
{
	struct device *dev = &dsi->dev;
	/* 1023 is about 340 cd/m2; the brighter range is left out on purpose */
	const struct backlight_properties bp = { .type = BACKLIGHT_RAW, .brightness = 400, .max_brightness = 1023 };
	struct cover *s = devm_drm_panel_alloc(dev, struct cover, panel, &cover_funcs, DRM_MODE_CONNECTOR_DSI);
	int ret;

	if (IS_ERR(s)) return PTR_ERR(s);
	ret = devm_regulator_bulk_get_const(dev, ARRAY_SIZE(cover_supplies), cover_supplies, &s->supplies);
	if (ret) return dev_err_probe(dev, ret, "supplies\n");
	s->reset = devm_gpiod_get(dev, "reset", GPIOD_OUT_HIGH);	/* held in reset */
	if (IS_ERR(s->reset)) return dev_err_probe(dev, PTR_ERR(s->reset), "reset\n");
	s->dsi = dsi;
	INIT_DELAYED_WORK(&s->on_work, cover_on_work);
	mipi_dsi_set_drvdata(dsi, s);
	dsi->lanes = 4;
	dsi->format = MIPI_DSI_FMT_RGB888;
	dsi->mode_flags = MIPI_DSI_MODE_LPM | MIPI_DSI_CLOCK_NON_CONTINUOUS;
	s->panel.prepare_prev_first = true;
	s->panel.backlight = devm_backlight_device_register(dev, "cover", dev, s, &cover_bl_ops, &bp);
	if (IS_ERR(s->panel.backlight)) return dev_err_probe(dev, PTR_ERR(s->panel.backlight), "backlight\n");
	drm_panel_add(&s->panel);
	ret = mipi_dsi_attach(dsi);
	if (ret) { drm_panel_remove(&s->panel); return ret; }
	dev_info(dev, "cover screen ready\n");
	return 0;
}
static void cover_remove(struct mipi_dsi_device *dsi)
{
	struct cover *s = mipi_dsi_get_drvdata(dsi);

	cancel_delayed_work_sync(&s->on_work);
	mipi_dsi_detach(dsi);
	drm_panel_remove(&s->panel);
}
static const struct of_device_id cover_of[] = { { .compatible = "samsung,b5q-s6e3fc5" }, { } };
MODULE_DEVICE_TABLE(of, cover_of);
static struct mipi_dsi_driver cover_driver = {
	.probe = cover_probe, .remove = cover_remove,
	.driver = { .name = "panel-samsung-s6e3fc5-b5q", .of_match_table = cover_of, .dev_groups = cover_groups },
};
module_mipi_dsi_driver(cover_driver);
MODULE_DESCRIPTION("Galaxy Z Flip 5 cover screen");
MODULE_LICENSE("GPL");
