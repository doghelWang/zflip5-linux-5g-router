# The router

The kernel of the base project has no NAT, no iptables and no policy routing. So the address translation is done by a program:

```
guest -> hotspot (ap0) -> bridge -> own network room "router" -> tun -> sing-box -> 5G
```

- The guests live in their own network namespace. They reach the internet over the SIM, but **never your home network** or the phone's services.
- The phone itself uses home Wi-Fi when there is one, and 5G otherwise.
- Nobody on the mobile network can open a connection to the phone: `flip5-5g` drops such packets with `tc`.
- Devices on the home Wi-Fi can use 5G through an HTTP/SOCKS5 proxy (port 7890, with login, see `flip5-router status`).
- After 15 minutes without a guest the hotspot sleeps; a tap on *Proxy* wakes it (`flip5-router idle 0` switches this off).
- The hotspot stays on 2.4 GHz, also when the phone uses a 5 GHz Wi-Fi. The chip can hold one channel in each band. If the home Wi-Fi is on 2.4 GHz too, both must share a channel: the hotspot then follows it, and pauses for a few seconds when you change networks.

Names and passwords are made at random at the first start and stay in `/etc/flip5` (readable by root only).

## Optional: your own proxy servers

If `/etc/flip5/sing-box-sub.json` exists, guests' traffic goes through servers you name there, in [sing-box](https://sing-box.sagernet.org) format. Respect the law where you live.

```json
{"proxy_tags": ["server-1"],
 "chain_outbounds": [{"type": "...", "tag": "server-1", "detour": "entry"}],
 "entry_outbounds": [{"type": "...", "tag": "entry"}],
 "direct_domain_suffix": [], "direct_ips": []}
```

Without this file everything goes directly over 5G.
