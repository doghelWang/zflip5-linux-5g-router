"""bluez-alsa 4.1.1, src/a2dp-sbc.c: full packets, and less data while the air is crowded. python3 patch.py SOURCE_FOLDER"""
import sys
p=sys.argv[1]+'/src/a2dp-sbc.c'; s=open(p).read()
def r(a,b):
    global s; assert s.count(a)==1,(s.count(a),a); s=s.replace(a,b)
r("void *a2dp_sbc_enc_thread(struct ba_transport_thread *th) {\n",r'''/* ---- crowded air (flip5) ----
 * Watches how long a packet waits inside the Bluetooth chip until the headphones confirm it. This chip confirms in batches: 33 ms as a rule and
 * up to 65 ms with a good link. When others disturb, packets are repeated and it takes longer: then more music goes into one packet by a
 * smaller bit-pool, so there is time for repeating, before the headphones run dry (they keep 150 ms and more). */
#define CROWD_LATE 100
#define CROWD_VERY_LATE 140
#define CROWD_CALM 75
struct crowd {
	int fd, handle, queue;
	int level, levels;
	uint8_t bitpool[16];
	uint8_t frames[16];
	int64_t changed, calm, raised, last;
	int64_t sent[16];
	int hold;
	unsigned int packets, late;
	int worst;
	const char *test;
};

static int64_t crowd_ms(void) {
	struct timespec ts;
	clock_gettime(CLOCK_MONOTONIC, &ts);
	return (int64_t)ts.tv_sec * 1000 + ts.tv_nsec / 1000000;
}

static void crowd_init(struct crowd *c, int bt_fd, sbc_t *sbc, size_t payload, unsigned int min_bitpool) {

	memset(c, 0, sizeof(*c));
	c->fd = c->handle = -1;
	c->hold = 15000;
	c->calm = c->last = crowd_ms();
	c->raised = -1000000;
	c->test = getenv("FLIP5_CROWD_TEST");

	/* for every number of frames in a packet the best bit-pool that fits */
	const uint8_t top = sbc->bitpool;
	size_t n = payload / sbc_get_frame_length(sbc);
	if (n > 15) n = 15;
	if (n < 1) n = 1;
	c->bitpool[0] = top;
	c->frames[0] = n;
	c->levels = 1;
	const unsigned int low = min_bitpool > 21 ? min_bitpool : 21;
	for (n++; n <= 15 && c->levels < 16; n++) {
		unsigned int b = top;
		for (; b >= low; b--) {
			sbc->bitpool = b;
			if (sbc_get_frame_length(sbc) * n <= payload)
				break;
		}
		if (b < low)
			break;
		c->bitpool[c->levels] = b;
		c->frames[c->levels++] = n;
	}
	sbc->bitpool = top;

	struct l2cap_conninfo info;
	socklen_t len = sizeof(info);
	if (getsockopt(bt_fd, SOL_L2CAP, L2CAP_CONNINFO, &info, &len) == -1)
		return;
	struct sockaddr_hci addr = { .hci_family = AF_BLUETOOTH, .hci_dev = HCI_DEV_NONE, .hci_channel = HCI_CHANNEL_MONITOR };
	if ((c->fd = socket(AF_BLUETOOTH, SOCK_RAW | SOCK_CLOEXEC | SOCK_NONBLOCK, BTPROTO_HCI)) == -1 ||
			bind(c->fd, (struct sockaddr *)&addr, sizeof(addr)) == -1) {
		warn("Crowded air: no view of the link: %s", strerror(errno));
		if (c->fd != -1)
			close(c->fd);
		c->fd = -1;
		return;
	}
	c->handle = info.hci_handle;
	info("Crowded air: watching link %d, %d steps, %u frames per packet", c->handle, c->levels, c->frames[0]);

}

static void crowd_free(struct crowd *c) {
	if (c->fd == -1)
		return;
	info("Crowded air: %u packets, %u late, worst %d ms", c->packets, c->late, c->worst);
	close(c->fd);
	c->fd = -1;
}

/* called before every packet; true = the bit-pool has changed */
static bool crowd_check(struct crowd *c, sbc_t *sbc) {

	if (c->fd == -1)
		return false;

	uint8_t b[300];
	ssize_t len;
	while ((len = recv(c->fd, b, sizeof(b), MSG_DONTWAIT)) > 0 || (len == -1 && errno == EINTR)) {
		if (len < 6 + 4)
			continue;
		const unsigned int op = b[0] | b[1] << 8;
		const uint8_t *d = b + 6;
		if (op == 4 && ((d[0] | d[1] << 8) & 0xfff) == c->handle)
			c->sent[c->queue < 15 ? c->queue++ : 15] = c->last;
		else if (op == 3 && d[0] == 0x13)
			for (int i = 0; i < d[2] && 6 + 3 + (i + 1) * 4 <= len; i++) {
				const uint8_t *e = d + 3 + i * 4;
				if (((e[0] | e[1] << 8) & 0xfff) == c->handle)
{
					const int n = e[2] | e[3] << 8;
					c->queue = n < c->queue ? c->queue - n : 0;
					memmove(c->sent, c->sent + n, c->queue * sizeof(*c->sent));
				}
			}
	}
	const int64_t now = crowd_ms();
	/* the chip holds 8 at most; anything else is a counting error */
	if (c->queue > 10)
		c->queue = 0;
	int age = c->queue > 0 ? now - c->sent[0] : 0;
	if (c->test != NULL) {
		FILE *f;
		if ((f = fopen(c->test, "r")) != NULL) {
			int x;
			if (fscanf(f, "%d", &x) == 1)
				age += x;
			fclose(f);
		}
	}

	const int before = c->level;
	c->last = now;
	c->packets++;
	if (age > c->worst)
		c->worst = age;
	if (age >= CROWD_LATE) {
		c->late++;
		c->calm = now;
		if (now - c->changed > (age >= CROWD_VERY_LATE ? 60 : 200) && c->level < c->levels - 1) {
			if (now - c->raised < 45000)
				/* the last step up was too early: wait longer next time */
				c->hold = c->hold * 2 > 240000 ? 240000 : c->hold * 2;
			else if (c->level == 0)
				c->hold = 15000;
			/* a long stop: straight to the smallest, every further stop would be heard */
			c->level = age >= CROWD_VERY_LATE ? c->levels - 1 : c->level + 1;
		}
	}
	else if (age > CROWD_CALM)
		c->calm = c->calm + 200 > now ? now : c->calm + 200;
	else if (c->level > 0 && now - c->calm > c->hold && now - c->changed > c->hold) {
		c->level--;
		c->raised = now;
	}
	if (c->level == before)
		return false;
	c->changed = now;
	sbc->bitpool = c->bitpool[c->level];
	info("Crowded air: %d ms, step %d of %d: bit-pool %u, %u frames per packet", age, c->level, c->levels - 1, sbc->bitpool, c->frames[c->level]);
	return true;
}

void *a2dp_sbc_enc_thread(struct ba_transport_thread *th) {
''')
i=s.index("void *a2dp_sbc_enc_thread("); j=s.index("void *a2dp_sbc_dec_thread("); head,e,tail=s[:i],s[i:j],s[j:]
def q(a,b):
    global e; assert e.count(a)==1,(e.count(a),a); e=e.replace(a,b)
q("	const size_t mtu_write_payload_len = t->mtu_write - rtp_headers_len;\n	const size_t sbc_frame_len = sbc_get_frame_length(&sbc);\n",
"""	/* one packet of the robust 2 Mbit/s kind (2-DH5: 679 bytes with 4 bytes of L2CAP header) */
	const size_t mtu_write_payload_len = (t->mtu_write > 675 && t->mtu_write < 2000 ? 675 : t->mtu_write) - rtp_headers_len;
	size_t sbc_frame_len = sbc_get_frame_length(&sbc);
""")
a=e.index("	size_t ffb_pcm_len = sbc_frame_samples;\n"); b=e.index("	if (mtu_write_payload_len < sbc_frame_len)\n")
e=e[:a]+"	/* room for the largest packet and what has already arrived for the next one */\n	const size_t ffb_pcm_len = sbc_frame_samples * 16;\n\n"+e[b:]
q("	debug_transport_thread_loop(th, \"START\");\n","""	struct crowd crowd;
	crowd_init(&crowd, th->bt_fd, &sbc, mtu_write_payload_len, configuration->min_bitpool);
	pthread_cleanup_push(PTHREAD_CLEANUP(crowd_free), &crowd);

	debug_transport_thread_loop(th, "START");
""")
q("		ssize_t samples = ffb_len_in(&pcm);\n","		bool flush = false;\n		/* read what the next packet needs and no more, so that a skipped song stops at once */\n		ssize_t samples = sbc_frame_samples * crowd.frames[crowd.level] - ffb_len_out(&pcm);\n")
q("				sbc.bitpool = sbc_a2dp_get_bitpool(configuration, config.sbc_quality);\n				ffb_rewind(&pcm);\n","				sbc.bitpool = crowd.bitpool[crowd.level];\n				ffb_rewind(&pcm);\n")
q("""		case 0:
			ba_transport_stop_if_no_clients(t);
			continue;
		}
""","""		case 0:
			/* the music ends or pauses: the rest goes out in a smaller packet */
			flush = true;
			samples = 0;
		}
""")
a=e.index("		samples = ffb_len_out(&pcm);\n"); b=e.index("	}\n\nfail:\n"); body=e[a:b]
body=body.replace("		samples = ffb_len_out(&pcm);\n","""
		while (true) {

		if (crowd_check(&crowd, &sbc))
			sbc_frame_len = sbc_get_frame_length(&sbc);
		const size_t packet_frames = crowd.frames[crowd.level];

		samples = ffb_len_out(&pcm);
		/* only full packets: every packet, however small, needs its own time in the air */
		if ((size_t)samples < sbc_frame_samples * (flush ? 1 : packet_frames))
			break;
""")
body=body.replace("				sbc_frames < ((1 << 4) - 1)) {","				sbc_frames < packet_frames) {")
body=body.rstrip()+"\n		else\n			break;\n\n		}\n\n		if (flush)\n			ba_transport_stop_if_no_clients(t);\n\n"
e=e[:a]+body+e[b:]
q("""	debug_transport_thread_loop(th, "EXIT");\n""","""	debug_transport_thread_loop(th, "EXIT");\n	pthread_cleanup_pop(1);\n""")
s=head+e+tail
k=s.index('#include "a2dp.h"'); s=s[:k]+"#include <stdlib.h>\n#include <time.h>\n#include <unistd.h>\n#include <sys/socket.h>\n#include <bluetooth/bluetooth.h>\n#include <bluetooth/hci.h>\n#include <bluetooth/l2cap.h>\n\n"+s[k:]
open(p,'w').write(s); print('patched')
