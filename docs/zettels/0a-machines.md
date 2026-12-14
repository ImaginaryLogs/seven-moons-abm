# 0a Machines

`#hardware`

| Node | Hardware | Availability | Likely role |
|---|---|---|---|
| Desktop (WSL2) | Ryzen 5 3500 (AVX2, FMA), 23 GiB and 5 CPUs visible to WSL, GTX 1660 6 GB | Main | Development, primary worker |
| Proxmox node | CPU only, 2 GB | Assumed always on | Coordinator, telemetry |
| Laptop | GPU with 6 GB | Intermittent | Extra worker |

## Limits

- The GTX 1660 has no Tensor Cores, and 6 GB is below the smallest tier in the V2
  capacity table. The GPU also drives a display, so free memory is lower still.
- The other two CPUs have not been checked. Run this on each:
  `lscpu | grep -owE 'avx2|fma'`

Related: [4 Distributed](4-phase-distributed.md)
