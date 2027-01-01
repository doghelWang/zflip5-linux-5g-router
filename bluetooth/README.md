# Bluetooth earphones in crowded places

`patch.py` changes the SBC encoder of [bluez-alsa 4.1.1](https://github.com/arkq/bluez-alsa) (MIT):

- only full packets, each one 2-DH5, so about half as many packets go through the air;
- it watches how long the chip needs until the earphones confirm a packet. When the air is crowded (100 ms or more) it puts more sound into each packet with a smaller bit-pool. After a stall of 140 ms or more it goes straight to the smallest step, and it returns slowly (15 s, doubling up to 4 minutes).

```
tar xf bluez-alsa_4.1.1.orig.tar.xz && python3 patch.py bluez-alsa-4.1.1
cd bluez-alsa-4.1.1 && autoreconf -fi && ./configure --enable-ldac && make
```

`btmeas.py SECONDS` (root) measures a running connection and sends nothing: waiting time of every packet, signal, free channels, and real breaks of the sound.

Players need a reserve too. mpv's default ALSA buffer is 100 ms, and every longer stall then restarts the sound. Use `--alsa-buffer-time=500000 --alsa-periods=10` for Bluetooth.
Measured at a busy railway station: up to 70 restarts a minute before, none in 150 s after.
