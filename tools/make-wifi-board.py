#!/usr/bin/env python3
"""make-wifi-board.py bdwlang.elf OUT/board.bin [MAC] : Wi-Fi board data for ath11k from the phone's own file.
bdwlang.elf comes from /vendor/firmware/qca6490 of YOUR phone. It holds no MAC address, so one is written in (a random local one if you give none)
and the checksum is corrected. Not for prototypes (hardware revision 2), which use bdwlang.elf.qorvo. Why this is needed: docs/wifi-5ghz.md"""
import secrets, struct, sys
START, SIZE = 0x400, 0xe344
if len(sys.argv) not in (3, 4):
    sys.exit(__doc__)
b = bytearray(open(sys.argv[1], 'rb').read())
mac = bytes(int(x, 16) for x in sys.argv[3].split(':')) if len(sys.argv) == 4 else b'\x02' + secrets.token_bytes(5)


def xor():
    x = 0
    for v in struct.unpack('<%dH' % (SIZE // 2), b[START:START + SIZE]):
        x ^= v
    return x


assert b[:4] == b'\x7fELF' and len(b) >= START + SIZE and xor() == 0xffff, 'not the expected board file'
assert len(mac) == 6 and not mac[0] & 1, 'bad MAC address'
b[START + 0x0e:START + 0x14] = mac
b[START + 0x0a:START + 0x0c] = b'\0\0'
b[START + 0x0a:START + 0x0c] = struct.pack('<H', xor() ^ 0xffff)
assert xor() == 0xffff
open(sys.argv[2], 'wb').write(b)
print('written, MAC', ':'.join('%02x' % x for x in mac))
