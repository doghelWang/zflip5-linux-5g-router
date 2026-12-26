// SPDX-License-Identifier: GPL-2.0
/*
 * Live camera picture on the Flip 5 cover screen. Started by "flip5-photo --live", which sets the camera up.
 * usage: flip5-viewfinder VIDEO SENSOR ROTATION(90|270|0|180)     draws /dev/shm/flip5-ui.argb (720x748, cairo ARGB32) on top
 * stdin: ui (reload the overlay) | turn DEG | shoot | quit      stdout: one JSON line per event
 */
#include <errno.h>
#include <fcntl.h>
#include <linux/videodev2.h>
#include <poll.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/ioctl.h>
#include <sys/mman.h>
#include <time.h>
#include <unistd.h>
#define W 2104
#define H 1560
#define CW (W / 2)
#define CH (H / 2)
#define FW 720		/* frame buffer: across = canvas Y, down = 747 - canvas X */
#define FH 748
#define STRIDE 2944
#define N 4
static uint32_t ui[FW * FH]; static uint8_t out[STRIDE * FH], lut[3][1024]; static int stride, sfd, mapx[FW], mapy[FH], rot, rowwise;
static double now(void) { struct timespec t; clock_gettime(CLOCK_MONOTONIC, &t); return t.tv_sec + t.tv_nsec / 1e9; }
static void load_ui(void) { int f = open("/dev/shm/flip5-ui.argb", O_RDONLY); if (f >= 0) { if (read(f, ui, sizeof ui) != sizeof ui) memset(ui, 0, sizeof ui); close(f); } }
static void ctl(int id, int v) { struct v4l2_control c = { id, v }; ioctl(sfd, VIDIOC_S_CTRL, &c); }
static void light(double e)	/* lines at gain 1: longer light first (to 1/15 s), then gain */
{
	int x = e < 3100 ? e : 3100; double g = e / x; int ag = g > 1 ? 512 - 512 / g : 0;
	ctl(V4L2_CID_VBLANK, x + 12 - H > 32 ? x + 12 - H : 32); ctl(V4L2_CID_EXPOSURE, x); ctl(V4L2_CID_ANALOGUE_GAIN, ag > 480 ? 480 : ag);
}
/* The picture stands upright on the 748x720 canvas, cut to fill it. Seen from the front, so left and right are swapped like a mirror. */
static void geometry(void)
{
	double pw = rot % 180 ? CH : CW, ph = rot % 180 ? CW : CH, s = pw / 748 < ph / 720 ? pw / 748 : ph / 720;

	rowwise = rot % 180;
	for (int y = 0; y < FH; y++) { int p = (747 - y - 374) * s + pw / 2; mapy[y] = pw - 1 - p; if (mapy[y] < 0) mapy[y] = 0; }
	for (int x = 0; x < FW; x++) { mapx[x] = (x - 360) * s + ph / 2; if (mapx[x] < 0) mapx[x] = 0; }
}
static inline int raw(const uint8_t *r, int i) { const uint8_t *g = r + i / 4 * 5; return g[i & 3] << 2 | (g[4] >> (i & 3) * 2 & 3); }
static void draw(const uint8_t *p)
{
	for (int y = 0; y < FH; y++) {
		uint8_t *o = out + y * STRIDE;
		for (int x = 0; x < FW; x++, o += 4) {
			uint32_t u = ui[y * FW + x], a = u >> 24; int cx, cy, r, g, b;
			if (a == 255) { memcpy(o, &u, 4); continue; }
			switch (rot) { case 90: cx = mapx[x]; cy = CH - 1 - mapy[y]; break; case 270: cx = CW - 1 - mapx[x]; cy = mapy[y]; break;
			case 0: cx = mapy[y]; cy = mapx[x]; break; default: cx = CW - 1 - mapy[y]; cy = CH - 1 - mapx[x]; }
			const uint8_t *l = p + 2 * cy * stride, *m = l + stride;
			b = lut[2][raw(l, 2 * cx)]; g = lut[1][(raw(l, 2 * cx + 1) + raw(m, 2 * cx)) / 2]; r = lut[0][raw(m, 2 * cx + 1)];
			if (a) { int k = 255 - a; r = (u >> 16 & 255) + r * k / 255; g = (u >> 8 & 255) + g * k / 255; b = (u & 255) + b * k / 255; }
			o[0] = b; o[1] = g; o[2] = r; o[3] = 0;
		}
	}
}
static double G5[1024];
static void tone(const double wb[3], double top)
{
	for (int c = 0; c < 3; c++) for (int i = 0; i < 1024; i++) { double v = (i - 64) * wb[c] / top; int k = v <= 0 ? 0 : v >= 1 ? 1023 : v * 1023; lut[c][i] = G5[k]; }
}
int main(int c, char **v)
{
	struct { void *p; } bf[N]; double e = 1500, wb[3] = { 1.6, 1, 1.6 }, t0 = now(), last = t0; int n = 0, type = V4L2_BUF_TYPE_VIDEO_CAPTURE_MPLANE, stop = 0, shot = 0, fr = 0; char line[64]; int ll = 0;
	if (c < 4) return 2;
	int vfd = open(v[1], O_RDWR | O_NONBLOCK), fb = open("/dev/fb0", O_WRONLY); sfd = open(v[2], O_RDWR); rot = atoi(v[3]);
	if (vfd < 0 || sfd < 0 || fb < 0) { perror("open"); return 1; }
	for (int i = 0; i < 1024; i++) { double x = i / 1023.; x = x <= .0031308 ? 12.92 * x : 1.055 * __builtin_pow(x, 1 / 2.4) - .055; G5[i] = x * 255 + .5; }
	setvbuf(stdout, NULL, _IOLBF, 0); fcntl(0, F_SETFL, O_NONBLOCK); geometry(); load_ui(); tone(wb, 700); light(e);
	struct v4l2_format f = { .type = type }; if (ioctl(vfd, VIDIOC_G_FMT, &f) || f.fmt.pix_mp.width != W || f.fmt.pix_mp.height != H) { fprintf(stderr, "wrong picture size\n"); return 1; }
	stride = f.fmt.pix_mp.plane_fmt[0].bytesperline;
	struct v4l2_requestbuffers rq = { .count = N, .type = type, .memory = V4L2_MEMORY_MMAP }; if (ioctl(vfd, VIDIOC_REQBUFS, &rq) || rq.count != N) { perror("buffers"); return 1; }
	for (int i = 0; i < N; i++) {
		struct v4l2_plane pl = { 0 }; struct v4l2_buffer b = { .index = i, .type = type, .memory = V4L2_MEMORY_MMAP, .m.planes = &pl, .length = 1 };
		if (ioctl(vfd, VIDIOC_QUERYBUF, &b)) { perror("query"); return 1; }
		bf[i].p = mmap(NULL, pl.length, PROT_READ, MAP_SHARED, vfd, pl.m.mem_offset); if (bf[i].p == MAP_FAILED || ioctl(vfd, VIDIOC_QBUF, &b)) { perror("map"); return 1; }
	}
	if (ioctl(vfd, VIDIOC_STREAMON, &type)) { perror("start"); return 1; }
	while (!stop) {
		struct pollfd pf[2] = { { vfd, POLLIN }, { 0, POLLIN } }; int r = poll(pf, 2, 3000);
		if (!r) { fprintf(stderr, "no picture for 3 s\n"); stop = 2; break; }
		if (pf[1].revents) { char ch; int k; while ((k = read(0, &ch, 1)) == 1) { if (ch != '\n') { if (ll < 60) line[ll++] = ch; continue; } line[ll] = 0; ll = 0;
				if (!strcmp(line, "ui")) load_ui(); else if (!strncmp(line, "turn ", 5)) { rot = atoi(line + 5); geometry(); } else if (!strcmp(line, "shoot")) shot = stop = 1; else if (!strcmp(line, "quit")) stop = 1; } if (!k) stop = 1; }
		if (stop || !(pf[0].revents & POLLIN)) { if (pf[0].revents & POLLERR) stop = 2; continue; }
		struct v4l2_plane pl = { 0 }; struct v4l2_buffer b = { .type = type, .memory = V4L2_MEMORY_MMAP, .m.planes = &pl, .length = 1 };
		if (ioctl(vfd, VIDIOC_DQBUF, &b)) { if (errno == EAGAIN) continue; perror("frame"); stop = 2; break; }
		double t = now(); n++;
		if (t - last > .058) {		/* about 15 pictures a second are plenty */
			const uint8_t *p = bf[b.index].p; last = t; draw(p);
			if (pwrite(fb, out, sizeof out, 0) < 0) perror("screen");
			if (!fr++) printf("{\"s\":\"live\"}\n");
			if (fr % 3 == 0) {	/* brightness and white balance from a coarse look */
				static int hi[1024]; double s[3] = { 0 }; int k = 0, tot = 0, q = 1023; memset(hi, 0, sizeof hi);
				for (int y = 8; y < CH - 8; y += 12) for (int x = 8; x < CW - 8; x += 12) { const uint8_t *l = p + 2 * y * stride, *m = l + stride; int B = raw(l, 2 * x), G = raw(l, 2 * x + 1), R = raw(m, 2 * x + 1); hi[G]++; tot++; if (G > 74 && G < 850 && R < 850 && B < 850) { s[0] += R - 64; s[1] += G - 64; s[2] += B - 64; k++; } }
				for (int a = 0; q > 0 && a < tot / 100; q--) a += hi[q];
				double k2 = 650. / (q - 64 > 4 ? q - 64 : 4); if (q > 980) k2 = .5; if (k2 > 2.5) k2 = 2.5;
				if (k2 < .85 || k2 > 1.18) { e *= k2 > 1 ? 1 + (k2 - 1) * .6 : k2; if (e < 4) e = 4; if (e > 3100 * 15) e = 3100 * 15; light(e); }
				if (k > 50) for (int a = 0; a < 3; a += 2) { double g = s[1] / (s[a] > 1 ? s[a] : 1); if (g < 1) g = 1; if (g > 3) g = 3; wb[a] += (g - wb[a]) * .2; }
				double top = q - 64; if (top < 60) top = 60; if (top > 900) top = 900; static double tp = 700; tp += (top * 1.08 - tp) * .3; tone(wb, tp);
			}
		}
		ioctl(vfd, VIDIOC_QBUF, &b);
	}
	ioctl(vfd, VIDIOC_STREAMOFF, &type);
	fprintf(stderr, "%d camera pictures, %d shown, %.1f per second\n", n, fr, fr / (now() - t0));
	if (shot) printf("{\"s\":\"shot\",\"light\":%.0f}\n", e);
	return stop == 2;
}
