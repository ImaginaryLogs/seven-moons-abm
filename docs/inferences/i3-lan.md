# i3 LAN and WSL2

`#hardware` · for [phase 4](../zettels/4-phase-distributed.md)

- WSL2's default NAT networking will likely stop other machines from connecting
  to a process inside WSL.
- Mirrored mode (`networkingMode=mirrored` under `[wsl2]` in `.wslconfig`, Windows
  11 22H2 or later) allows LAN connections. The Windows firewall may also need a
  rule.
- Alternative: workers connect outwards to the coordinator on Proxmox, so nothing
  has to connect into WSL. This fits an intermittent laptop too. Try this first.

Links: [sources](../sources/wsl-networking.md)
