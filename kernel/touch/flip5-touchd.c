// SPDX-License-Identifier: GPL-2.0
/*
 * Touch for the Galaxy Z Flip 5 cover screen: Synaptics S3908 (TCM protocol, Samsung 16-byte events) on SPI.
 * The hardware SPI port needs a DMA engine that does not start under this kernel, so the wires are driven as gpios.
 * Makes an ordinary Linux touchscreen (uinput). usage: flip5-touchd [-v] [-i (identify only)]
 * Event format after synaptics_s3916_sec.c, Copyright (C) 2026 Jerry-zirui.
 */
#include <dirent.h>
#include <errno.h>
#include <fcntl.h>
#include <linux/gpio.h>
#include <linux/uinput.h>
#include <poll.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/ioctl.h>
#include <time.h>
#include <unistd.h>
enum { MISO = 2, MOSI = 3, IRQ = 55, CLK = 118, CS = 119 };
static int out, in, irq, ui, verbose, retries, lost;
static void die(const char *m) { perror(m); exit(1); }
static int lines(int chip, const unsigned *o, int n, uint64_t fl, uint64_t val)
{
	struct gpio_v2_line_request r = { .num_lines = n };
	for (int i = 0; i < n; i++) r.offsets[i] = o[i];
	strcpy(r.consumer, "flip5-touchd"); r.config.flags = fl;
	if (fl & GPIO_V2_LINE_FLAG_OUTPUT) { r.config.num_attrs = 1; r.config.attrs[0].attr.id = GPIO_V2_LINE_ATTR_ID_OUTPUT_VALUES; r.config.attrs[0].attr.values = val; r.config.attrs[0].mask = (1u << n) - 1; }
	if (ioctl(chip, GPIO_V2_GET_LINE_IOCTL, &r) < 0) die("gpio request");
	return r.fd;
}
static void set(uint64_t bits, uint64_t mask) { struct gpio_v2_line_values v = { bits, mask }; ioctl(out, GPIO_V2_LINE_SET_VALUES_IOCTL, &v); }
static int get(int fd) { struct gpio_v2_line_values v = { 0, 1 }; ioctl(fd, GPIO_V2_LINE_GET_VALUES_IOCTL, &v); return v.bits & 1; }
static void xfer(const uint8_t *tx, uint8_t *rx, int n)	/* mode 0; out lines: 0 CLK, 1 MOSI, 2 CS */
{
	set(0, 4);
	for (int i = 0; i < n; i++) {
		uint8_t t = tx ? tx[i] : 0xff, r = 0;
		if (!tx && !i) set(2, 3);
		for (int b = 7; b >= 0; b--) {
			if (tx) set((t >> b & 1) << 1, 3);
			set(1, 1); r = r << 1 | get(in); set(0, 1);
		}
		if (rx) rx[i] = r;
	}
	set(4, 4);
}
static int msg(uint8_t *code, uint8_t *p, int max)	/* one message; -1 = nothing sensible */
{
	usleep(100);
	uint8_t h[4], b[1100]; int n, o;
	xfer(NULL, h, 4);
	if (verbose > 1) printf("hdr %02x %02x %02x %02x\n", h[0], h[1], h[2], h[3]);
	if (h[0] != 0xa5) return -1;
	if (h[1] == 3) { xfer(NULL, b, 1100); return -1; }	/* joined in the middle of a message: read it away */
	*code = h[1]; n = h[2] | h[3] << 8;
	if (!n) return 0;
	if (n > max || n > 1024) return -1;
	for (int i = 0;; i++) {			/* the chip needs a moment to get the rest ready */
		usleep(i ? 400 : 200); xfer(NULL, b, n + 3);
		for (o = 0; o < 3 && !(b[o] == 0xa5 && b[o + 1] == 3); o++) ;
		if (o < 3) break;
		retries++;
		if (i == 5) { lost++; return -1; }
	}
	memcpy(p, b + o + 2, n); return n;
}
static int cmd(uint8_t c, const uint8_t *arg, int len, uint8_t *p, int max)
{
	uint8_t t[16] = { c, len, 0 }, code; int n;
	memcpy(t + 3, arg, len); xfer(t, NULL, len + 3);
	for (int i = 0; i < 50; i++) {
		usleep(10000); n = msg(&code, p, max);
		if (n < 0 || code == 0) continue;
		if (verbose) printf("cmd %02x: answer %02x n %d\n", c, code, n);
		if (code == 1) return n;
		if (code < 0x10) { fprintf(stderr, "cmd %02x: status %02x\n", c, code); return -code; }
	}
	return -100;
}
/* Put the chip in a known state. 0 = ready to report fingers. */
static int start(void)
{
	uint8_t p[1100], code, x = 4; int n, ok = 0;
	for (int i = 0; i < 8 && !get(irq); i++) { msg(&code, p, 1024); usleep(3000); }
	xfer((uint8_t[]){ 4, 0, 0 }, NULL, 3);			/* restart; it greets with report 0x10 */
	for (int i = 0; i < 100 && !ok; i++) { usleep(10000); if (!get(irq)) { n = msg(&code, p, 1024); if (verbose) printf("after reset: %02x n %d\n", n < 0 ? 0xff : code, n); ok = n > 18 && code == 0x10; } }
	if (!ok) fprintf(stderr, "no greeting after reset\n");
	usleep(100000);
	for (int i = 0; i < 8 && !get(irq); i++) { msg(&code, p, 1024); usleep(3000); }
	if ((n = cmd(2, NULL, 0, p, 1024)) <= 18) { fprintf(stderr, "identify: %d\n", n); return -1; }
	printf("chip: mode %d part %.16s\n", p[1], p + 2);
	x = 0x11; cmd(6, &x, 1, p, 1024);
	for (x = 0xc0; x <= 0xc2; x++) if ((n = cmd(5, &x, 1, p, 1024)) < 0) { fprintf(stderr, "enable %02x: %d\n", x, n); return -1; }
	return 0;
}
static void ev(int t, int c, int v) { struct input_event e = { .type = t, .code = c, .value = v }; if (write(ui, &e, sizeof e) < 0) die("uinput"); }
static void mkinput(void)
{
	struct uinput_setup s = { .id = { BUS_SPI, 0x06cb, 0x3908, 1 }, .name = "Flip 5 cover touch" };
	int a[][2] = { { ABS_MT_SLOT, 9 }, { ABS_MT_TRACKING_ID, 65535 }, { ABS_MT_POSITION_X, 4095 }, { ABS_MT_POSITION_Y, 4095 }, { ABS_X, 4095 }, { ABS_Y, 4095 } };
	if ((ui = open("/dev/uinput", O_WRONLY)) < 0) die("/dev/uinput");
	ioctl(ui, UI_SET_EVBIT, EV_ABS); ioctl(ui, UI_SET_EVBIT, EV_KEY); ioctl(ui, UI_SET_KEYBIT, BTN_TOUCH); ioctl(ui, UI_SET_PROPBIT, INPUT_PROP_DIRECT);
	for (int i = 0; i < 6; i++) { struct uinput_abs_setup u = { .code = a[i][0], .absinfo.maximum = a[i][1] }; if (ioctl(ui, UI_ABS_SETUP, &u) < 0) die("abs"); }
	if (ioctl(ui, UI_DEV_SETUP, &s) < 0 || ioctl(ui, UI_DEV_CREATE) < 0) die("uinput create");
}
int main(int c, char **v)
{
	int chip = -1, only = 0, down = 0, id = 0; uint8_t p[1100], code; DIR *d = opendir("/sys/bus/gpio/devices"); struct dirent *e; char a[300], r[600];
	for (int i = 1; i < c; i++) { verbose += !strcmp(v[i], "-v"); only |= !strcmp(v[i], "-i"); }
	setvbuf(stdout, NULL, _IOLBF, 0);
	while (d && (e = readdir(d))) {
		if (strncmp(e->d_name, "gpiochip", 8)) continue;
		snprintf(a, sizeof a, "/sys/bus/gpio/devices/%s", e->d_name); ssize_t n = readlink(a, r, sizeof r - 1); if (n < 0) continue; r[n] = 0;
		if (strstr(r, "f100000.pinctrl")) { snprintf(a, sizeof a, "/dev/%s", e->d_name); chip = open(a, O_RDWR); }
	}
	if (chip < 0) die("main gpio chip");
	out = lines(chip, (unsigned[]){ CLK, MOSI, CS }, 3, GPIO_V2_LINE_FLAG_OUTPUT, 4 | 2);
	in = lines(chip, (unsigned[]){ MISO }, 1, GPIO_V2_LINE_FLAG_INPUT, 0);
	irq = lines(chip, (unsigned[]){ IRQ }, 1, GPIO_V2_LINE_FLAG_INPUT | GPIO_V2_LINE_FLAG_EDGE_FALLING, 0);
	usleep(20000); struct timespec t0, t1; clock_gettime(CLOCK_MONOTONIC, &t0);
	for (int i = 0; only && i < 5; i++) { int n = msg(&code, p, 1024); if (only) printf("start: irq %d n %d code %02x\n", get(irq), n, n >= 0 ? code : 0); usleep(5000); }
	clock_gettime(CLOCK_MONOTONIC, &t1);
	int n = only ? cmd(2, NULL, 0, p, 1024) : 0;
	if (!only) ;
	else if (n > 18) printf("chip: protocol %d mode %d part %.16s (probe %.1f ms)\n", p[0], p[1], p + 2, (t1.tv_sec - t0.tv_sec) * 1e3 + (t1.tv_nsec - t0.tv_nsec) / 1e6);
	else printf("identify failed: %d\n", n);
	if (only) return n <= 18;
	for (int i = 0; start(); i++) if (i == 4) return 1;
	mkinput(); printf("touch ready\n");
	time_t seen = time(NULL), told = seen; struct timespec tn; double last = 0, up = 0, now;
	for (;;) {
		clock_gettime(CLOCK_MONOTONIC, &tn); now = tn.tv_sec + tn.tv_nsec / 1e9;
		if (down && now - last > 0.5) {			/* a missed "finger up" must not block the next tap */
			for (int s = 0; s < 10; s++) if (down >> s & 1) { ev(EV_ABS, ABS_MT_SLOT, s); ev(EV_ABS, ABS_MT_TRACKING_ID, -1); }
			down = 0; ev(EV_KEY, BTN_TOUCH, 0); ev(EV_SYN, SYN_REPORT, 0);
		}
		if (!down && (retries || lost) && time(NULL) - told > 60) { printf("reads repeated %d, lost %d\n", retries, lost); retries = lost = 0; told = time(NULL); }
		if (!down && time(NULL) - seen >= 30) {		/* quiet: make sure it still listens */
			seen = time(NULL);
			if (get(irq) && cmd(2, NULL, 0, p, 1024) <= 18 && cmd(2, NULL, 0, p, 1024) <= 18) { fprintf(stderr, "chip went silent, starting it again\n"); if (start()) return 1; }
		}
		struct pollfd f = { irq, POLLIN }; struct gpio_v2_line_event le[16];
		if (get(irq)) { poll(&f, 1, down ? 100 : 2000); if (f.revents) (void)!read(irq, le, sizeof le); if (get(irq) && !f.revents) continue; }
		n = msg(&code, p, 1024); if (n < 0) { usleep(3000); continue; }
		if (verbose) { printf("report %02x n %d:", code, n); for (int i = 0; i < n && i < 32; i++) printf(" %02x", p[i]); puts(""); }
		if (code == 0x10) { fprintf(stderr, "chip restarted by itself\n"); if (start()) return 1; continue; }
		if (code == 0xc1) { seen = time(NULL); last = now; }
		if (code != 0xc1) { if (!code) usleep(2000); continue; }
		for (int o = 0; o + 16 <= n; o += 16) {
			uint8_t *b = p + o; int slot = b[0] >> 2 & 15, act = b[0] >> 6;
			if (b[0] & 3 || slot > 9 || !act) continue;
			if (act == 2 && !(down >> slot & 1) && now - up < 0.3) continue;	/* late repeat after finger up */
			int X = b[1] << 4 | b[3] >> 4, Y = b[2] << 4 | (b[3] & 15);
			ev(EV_ABS, ABS_MT_SLOT, slot);
			if (act == 3) { ev(EV_ABS, ABS_MT_TRACKING_ID, -1); down &= ~(1 << slot); up = now; }
			else { if (!(down >> slot & 1)) { ev(EV_ABS, ABS_MT_TRACKING_ID, id = (id + 1) & 0xffff); down |= 1 << slot; } ev(EV_ABS, ABS_MT_POSITION_X, X); ev(EV_ABS, ABS_MT_POSITION_Y, Y); if (!slot) { ev(EV_ABS, ABS_X, X); ev(EV_ABS, ABS_Y, Y); } }
			ev(EV_KEY, BTN_TOUCH, !!down);
		}
		ev(EV_SYN, SYN_REPORT, 0);
	}
}
