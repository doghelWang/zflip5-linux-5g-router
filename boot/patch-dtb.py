#!/usr/bin/env python3
"""patch-dtb.py IN.dtb OUT.dtb : two fixes for the device tree of the mainline kernel on the Z Flip 5 (b5q).
1. Five voltage rails get the values Samsung uses. The reference-board values are wrong for this phone (1.8 V parts got up to 3.2 V).
2. The touch line of the inner screen (/i2c-tsp) gives up after 2 ms per clock edge instead of 100 ms.
   With a dead or unpowered inner screen the start is about 30 s quicker. The line stays, so the i2c bus numbers do not move."""
import struct, sys
RAILS = {'ldo14': 1800000, 'ldo13': 1800000, 'ldo2': 1800000, 'ldo11': 1048000, 'ldo12': 1600000}      # in regulators-0


def patch(b):
    b = bytearray(b)
    magic, total, so, sto = struct.unpack_from('>4I', b)
    ssize, = struct.unpack_from('>I', b, 32)
    assert magic == 0xd00dfeed and total <= len(b) and sto + ssize == total, 'unexpected layout of the device tree'
    name = lambda n: bytes(b[sto + n:b.index(0, sto + n)]).decode()
    new = b'i2c-gpio,timeout-ms\0'
    o, path, rails, tsp = so, [], 0, 0
    while True:
        t, = struct.unpack_from('>I', b, o)
        o += 4
        if t == 1:
            e = b.index(0, o)
            path.append(bytes(b[o:e]).decode())
            o = (e + 4) & ~3
        elif t == 2:
            path.pop()
        elif t == 3:
            n, k = struct.unpack_from('>2I', b, o)
            p = name(k)
            if len(path) > 1 and path[-2] == 'regulators-0' and path[-1] in RAILS and p in ('regulator-min-microvolt', 'regulator-max-microvolt'):
                print('%s %s: %d -> %d' % (path[-1], p, struct.unpack_from('>I', b, o + 8)[0], RAILS[path[-1]]))
                struct.pack_into('>I', b, o + 8, RAILS[path[-1]])
                rails += 1
            if path == ['', 'i2c-tsp'] and p == 'i2c-gpio,delay-us':
                assert n == 4 and b[o + 8:o + 12] == b'\0\0\0\2'
                struct.pack_into('>I', b, o + 4, ssize)      # same value 2, new meaning: time limit in ms
                tsp += 1
            o = (o + 8 + n + 3) & ~3
        elif t == 9:
            break
    assert rails == 10 and tsp == 1, 'this is not the device tree this script was written for (rails %d, touch line %d)' % (rails, tsp)
    b = b[:total] + new
    struct.pack_into('>I', b, 4, total + len(new))
    struct.pack_into('>I', b, 32, ssize + len(new))
    return bytes(b)


if __name__ == '__main__':
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    open(sys.argv[2], 'wb').write(patch(open(sys.argv[1], 'rb').read()))
