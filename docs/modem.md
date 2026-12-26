# The modem

**Problem:** the modem started under mainline Linux, all its services were there, but it stayed "offline" and refused to go online (`InvalidTransition`), without any radio band.

**Cause:** the modem loads its radio description (RF card library, below `modem_pr/so/`) from the main processor over a small file service. For the first look it asks for only 52 bytes with the option `rsize`. The `tqftpserv` in Ubuntu 24.04 ignores that option and sends ten full blocks. The library fails to load, so the modem believes it has no radio.

**Fix:** a current [tqftpserv](https://github.com/linux-msm/tqftpserv). The modem then goes online by itself.

Other things that were needed:

- **Data path.** The kernel's `ipa` driver needs changes for this firmware (`kernel/modem/0006-ipa-b5q.patch`). `kernel/build.sh` builds it as a separate module with its own name; an overlay (`b5q-modem.dtso`) switches the modem on in the running system, so the start image stays unchanged.
- **Calibration.** `rmtfs` runs on *copies* of the calibration partitions. The originals are never written.
- **SIM.** Sometimes the modem leaves the card inactive and ModemManager reports `sim-missing`. `sim-activate.py` switches the session on.
- **Quick start.** If the first data request comes too soon, the modem loses it and repeats it only after 16 s. `flip5-5g` renews the radio instead (about 2 s). `mm-fast.c` removes waits in ModemManager that make no sense for a built-in modem.
- **Crash.** A crashed modem cannot be started again without restarting the phone. `flip5-5g` does that, at most three times a day.

The access point name is chosen from the SIM's operator (table in `flip5-5g`). For other operators write yours into `/etc/flip5/apn`.
