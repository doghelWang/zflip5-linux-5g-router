# Safety first

## Check that it is the same phone

The start image and some scripts use fixed partition numbers. On the phone this was made on (`b5q`, SM-F731x):

| Number | Name | Used for |
|---|---|---|
| `sda23` | recovery | our start image |
| `sda29` | cache | rescue system |
| `sda35` | userdata | Ubuntu (Android's data is erased) |
| `sda7` | param | first 4 bytes = "start recovery" flag |
| `sda10` | misc | Android's one-time start command, is cleared |

Compare with your phone (rooted Android or any Linux on it): `ls -l /dev/block/by-name/`. **If one number differs, change it in `boot/init`, `boot/to-android`, `rescue/` and `flip5-guard` before anything else.**

## Back up, and keep the copies somewhere else

`efs`, `sec_efs`, `modemst1`, `modemst2`, `fsg`, `fsc`, `persist`, `param`, `misc`, `recovery`, `boot`, `init_boot`, `vendor_boot`, `dtbo`, `vbmeta`, `vbmeta_system`

The first six hold calibration and identity of the radio. They exist only once in the world: without them the phone has no mobile network, in Android either. **Never publish them**, they identify your phone.

## What the software does to protect the phone

- Only `recovery`, `cache`, `userdata`, the flag in `param` and the command in `misc` are written. The radio partitions are only ever read; the modem works on copies.
- New parts (modem, graphics, sound, low power, extras) stay off after two or three starts that did not end well, until you run `... reset`.
- A software watchdog restarts the phone when the system hangs. There is **no hardware watchdog**: a complete freeze needs Volume Down + Power for 10–15 s.
- After three failed starts the rescue system starts by itself.
- Charging stops at 75 % and pauses above 68 °C. The battery's own temperature sensor is not readable under Linux, so the chip temperature is used. Keep the phone in the open, not under cloth or in a drawer.

## Going back to Android

Flash Samsung's original firmware in download mode (Odin, or Heimdall on Linux and macOS). Have the files and a working flash tool ready **before** you start.
