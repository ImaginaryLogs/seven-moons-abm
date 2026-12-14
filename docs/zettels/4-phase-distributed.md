# 4 Phase: Distributed

`#phase` · previous [3](3-phase-gpu.md) · machines [0a](0a-machines.md)

| Milestone | Work | Done when |
|---|---|---|
| 4.1 Local | Several processes on one machine, `std::net` TCP, `serde` | Matches the single-process run |
| 4.2 Partition | Split the world by region and exchange border agents | No agent is lost or duplicated |
| 4.3 LAN | Coordinator on Proxmox, worker on the desktop | A run completes across two machines |
| 4.4 Intermittency | Laptop joins and leaves; heartbeats, checkpoints, reassignment | Unplugging it does not end the run |
| 4.5 Mixed hardware | Workers report AVX2 and GPU; load follows speed | Faster nodes carry more agents |

## Design notes

- Workers advance in lockstep: exchange messages, then start the next tick.
- Frame messages with a length prefix. Move to `tokio` only if blocking I/O hurts.
- The coordinator has 2 GB, so it keeps summaries and checkpoints on disk, not the
  whole world in memory.
- Keep the ports on the LAN only.

See [LAN and WSL2](../inferences/i3-lan.md).

## Parked until this phase

- Do the Proxmox node and laptop support AVX2? (`lscpu | grep -owE 'avx2|fma'`)
- Which Windows version does the desktop run?
- What OS and GPU does the laptop have?
