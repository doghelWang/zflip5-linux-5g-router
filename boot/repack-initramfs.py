#!/usr/bin/env python3
"""repack-initramfs.py BASE.cpio.gz YOUR_KEY.pub OUT.cpio.gz : puts our init and your SSH key into the initramfs of postmarketOS_on_zflip5.
The SSH host key of the base image is removed: it is public, so nobody should use it."""
import gzip, os, sys
if len(sys.argv) != 4:
    sys.exit(__doc__)
here = os.path.dirname(os.path.abspath(__file__))
rd = lambda p: open(p, 'rb').read()
key = rd(sys.argv[2])
assert key.startswith((b'ssh-', b'ecdsa-', b'sk-')), 'the second file must be a PUBLIC key'
src = gzip.open(sys.argv[1]).read()
replace = {'init': rd(here + '/init'), 'root/.ssh/authorized_keys': key}
drop = {'etc/dropbear/dropbear_ed25519_host_key', 'etc/dropbear/dropbear_ed25519_host_key.pub'}
out, seen, p = bytearray(), set(), 0


def put(f, name, data):
    n = name.encode() + b'\0'
    f = list(f)
    f[2] = f[3] = f[12] = 0
    f[6], f[11] = len(data), len(n)
    for part in (b'070701' + b''.join(b'%08X' % x for x in f) + n, data):
        out.extend(part)
        out.extend(b'\0' * (-len(out) % 4))


while True:
    assert src[p:p + 6] == b'070701', 'not a newc archive'
    f = [int(src[p + 6 + 8 * i:p + 14 + 8 * i], 16) for i in range(13)]
    name = src[p + 110:p + 110 + f[11] - 1].decode()
    d = (p + 110 + f[11] + 3) & ~3
    data = src[d:d + f[6]]
    p = (d + f[6] + 3) & ~3
    if name == 'TRAILER!!!':
        break
    k = name[2:] if name.startswith('./') else name
    if k in drop:
        seen.add(k)
        continue
    if k in replace:
        data = replace[k]
        seen.add(k)
    put(f, name, data)
assert seen >= set(replace), 'the base image does not hold: %s' % (set(replace) - seen)
put([900001, 0o100755, 0, 0, 1] + [0] * 8, 'sbin/to-android', rd(here + '/to-android'))
put([0, 0, 0, 0, 1] + [0] * 8, 'TRAILER!!!', b'')
open(sys.argv[3], 'wb').write(gzip.compress(bytes(out), 9))
print('ok:', sys.argv[3])
