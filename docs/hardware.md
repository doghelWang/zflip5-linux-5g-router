# Other findings

**USB.** The data lines go through a switch in the MAX77705 (I2C `0x25`). Without the command `0x06 0x09` the cable only charges. `boot/flip5-usbswitch` sends it during the start.

**Voltages.** Five supply rails have reference-board values in the device tree. One 1.8 V rail (NFC, touch) got 3.2 V. `boot/patch-dtb.py` sets Samsung's values.

**Slow start.** With a dead inner screen the kernel waited 32 s for its touch chip. The same script shortens this to 2.5 s.

**Outer screen** (S6E3FC5, 720 x 748, DSI1). After power-on it shows noise until the refresh rate has been changed once (60 → 90 → 60 Hz) while pictures arrive. Keep the pauses of 0.3 s. Never unload the panel driver: the phone hangs.

**Outer touch** (Synaptics S3908 over SPI). Wait 100–200 µs between header and data, or most taps are lost. A finger can "tremble": the glass loses it for 6–9 ms. Real double taps start at about 80 ms.

**Power.** The bootloader asks for full memory speed and never lets go. `flip5-lowpower` releases this after the start (1.4 → 1.06 W). The outer screen or `b5q_dispvote` must be loaded first.

**Wi-Fi antennas.** After a search the chip may use one antenna about 45 dB weaker and waste almost 1 W. Switching Bluetooth off and on clears it; `flip5-power` does that. (Measured with the old board file.)

**Charging.** Charger and fuel gauge are readable, the battery temperature is not. Never set a fixed input current: a port that offers 1.5 A switched its power off at 1.8 A. `flip5-guard` reads the offer from the USB-C controller.

**Temperature.** `pm8550-thermal` always says 37 °C. Use `aoss0-thermal`.
