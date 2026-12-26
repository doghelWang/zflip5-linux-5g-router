#!/usr/bin/python3
"""Switches on the SIM inside the modem ("provisioning session") if the modem did not do it by itself.
Some modem versions leave the card inactive after a start; ModemManager then reports "sim-missing".
Only a runtime request over QMI: nothing is written to the modem's memory. usage: sim-activate.py [--dry]"""
import re, subprocess, sys, time
DEV = 'qrtr://0'
NAMES = {1: ('Primary GW', 'primary-gw-provisioning'), 2: ('Secondary GW', 'secondary-gw-provisioning')}


def qmi(*a):
    try:
        r = subprocess.run(['qmicli', '-d', DEV, *a], capture_output=True, text=True, timeout=20)
        return r.returncode == 0, r.stdout + r.stderr
    except (OSError, subprocess.TimeoutExpired) as e:
        return False, str(e)


def cards(text):
    """{slot: AID of the USIM application, '' if there is a card without one}"""
    found = {}
    for part in re.split(r'(?m)^\s*Slot \[', text)[1:]:
        if not re.search(r"Card state: 'present'", part):
            continue
        aid = re.search(r"Application type:\s+'usim.*?Application ID:\s*\n\s*((?:[0-9A-Fa-f]{2}:)+[0-9A-Fa-f]{2})", part, re.S)
        found[int(part.split(']')[0])] = aid[1] if aid else ''
    return found


def active(text, name):
    m = re.search(r'(?m)^\s*%s:\s*(.+)$' % re.escape(name), text)
    return bool(m) and "doesn't exist" not in m[1]


def main():
    end, text = time.monotonic() + 20, ''
    while time.monotonic() < end:
        ok, text = qmi('--uim-get-card-status')
        if ok and cards(text):
            break
        time.sleep(1)
    for slot, aid in cards(text).items():
        if slot not in NAMES:
            continue
        name, kind = NAMES[slot]
        if active(text, name):
            print('slot %d: active' % slot)
        elif not aid:
            print('slot %d: no USIM application on the card' % slot)
        elif '--dry' in sys.argv:
            print('slot %d: would be activated' % slot)
        else:
            ok, out = qmi('--uim-change-provisioning-session=session-type=%s,activate=yes,slot=%d,aid=%s' % (kind, slot, aid))
            print('slot %d: %s' % (slot, 'activated' if ok else 'failed: ' + out.strip()[-200:]))


if __name__ == '__main__':
    main()
