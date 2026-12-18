# Network: Seven Moons ABM

Entry point for the project plan. Tags are listed in [tags](tags.md).

```mermaid
flowchart LR
    P1["1 CPU only"] --> P2["2 AVX2"] --> P3["3 GPU"] --> P4["4 Distributed"]
    P3 -. side experiment .-> R["CUDA kernels in Rust"]
```

## Atlas

| Note | Contents |
|---|---|
| [0 Working agreement](../zettels/0-working-agreement.md) | Who writes what |
| [0a Machines](../zettels/0a-machines.md) | Hardware and what it limits |
| [1 CPU only](../zettels/1-phase-cpu.md) | Symbolic sandbox through scalar JEPA |
| [1a status.rs](../zettels/1a-status.md) | Template |
| [1b priority.rs](../zettels/1b-priority.md) | Template |
| [1c action.rs](../zettels/1c-action.md) | Template |
| [1g graph.rs and planner.rs](../zettels/1g-planner.md) | Template |
| [1h framing.rs and belief.rs](../zettels/1h-framing.md) | Template |
| [1i Scenarios as data](../zettels/1i-scenarios.md) | Plan |
| [1j JEPA and scratchpad](../zettels/1j-jepa-scratchpad.md) | Plan |
| [1k Economy scenarios](../zettels/1k-economy-scenarios.md) | Plan |
| [1l Controller](../zettels/1l-controller.md) | Plan |
| [1d Testing in Rust](../zettels/1d-rust-testing.md) | Guide |
| [1m Code map](../zettels/1m-code-map.md) | Where everything is |
| [2 AVX2](../zettels/2-phase-avx2.md) | SIMD |
| [3 GPU](../zettels/3-phase-gpu.md) | CUDA |
| [4 Distributed](../zettels/4-phase-distributed.md) | Three machines on the LAN |
| [5 Research direction](../zettels/5-research-direction.md) | Agent design and analysis |
| [6 Lore](../zettels/6-lore.md) | The metaphor behind the project |
| [7 Saves and graphics](../zettels/7-saves-and-graphics.md) | Watching and keeping worlds |
| [Names](names.md) | Terms and metaphors |

## Design documents

- [Architecture and implementation plan V2](../architecture-v2.md)
- [Synthesis and related literature](../synthesis-rrl.md)

## Open inferences

- [Gaps in the V2 specification](../inferences/i1-spec-gaps.md)
- [CUDA from Rust on this GPU](../inferences/i2-cuda-rust.md)
- [LAN and WSL2](../inferences/i3-lan.md)
- [Order effects](../inferences/i4-order-effects.md)

## Rules that hold across phases

1. The scalar CPU code is the reference. Every faster version is checked against it.
2. Runs are deterministic: one seed gives one history.
3. Agent data is fixed-size, with `u32` indices instead of pointers.
4. Measure before and after each optimisation.
