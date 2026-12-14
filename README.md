# Seven Moons ABM

![Rust](https://img.shields.io/badge/Rust-2024_edition-000000?logo=rust&logoColor=white)
![Status](https://img.shields.io/badge/status-planning-yellow)
![Phase](https://img.shields.io/badge/phase-1_CPU_only-blue)
![AVX2](https://img.shields.io/badge/AVX2-planned-lightgrey)
![CUDA](https://img.shields.io/badge/CUDA-planned-lightgrey?logo=nvidia&logoColor=white)

An agent-based model of bounded, explainable agents (dwarves, or *tao*), built
from the bottom up on psychology.

> The name comes from the story of Bakunawa, who eats the seven moons, and of a
> frightened world that agreed to bang its drums: a shared value.

**Current state:** design and documentation. The code is still a hello-world.

## Purpose

1. **Education first:** Rust, functional control flow, metaprogramming, parallel
   programming (threads, AVX2, CUDA) and distributed programming.
2. **Research second:** how shared values and decision behaviour emerge under
   scarcity, such as
   [order effects in choices](docs/inferences/i4-order-effects.md).

## Roadmap

| Phase | Focus |
|---|---|
| [1](docs/zettels/1-phase-cpu.md) | CPU only: symbolic agents, threads, a small JEPA model |
| [2](docs/zettels/2-phase-avx2.md) | AVX2 |
| [3](docs/zettels/3-phase-gpu.md) | GPU with CUDA |
| [4](docs/zettels/4-phase-distributed.md) | Distributed across a LAN |

## Project files

```text
seven-moons-abm/
├── Cargo.toml
├── README.md
├── src/
│   └── main.rs
└── docs/
    ├── networks/          maps and tags
    ├── zettels/           plans and templates
    ├── inferences/        working theories and definitions
    ├── sources/           links and abstracts
    ├── architecture-v2.md
    ├── synthesis-rrl.md
    ├── zettelkasten.md    documentation rules
    └── *.docx             original design documents
```

## Documentation

- [Project map](docs/networks/seven-moons.md): start here
- [Architecture and implementation plan V2](docs/architecture-v2.md)
- [Synthesis and related literature](docs/synthesis-rrl.md)
- [Terms and metaphors](docs/networks/names.md)
- [Definitions: mind, persona, spirit, soul](docs/inferences/definitions.md)
- [Research direction](docs/zettels/5-research-direction.md)
- [Working agreement](docs/zettels/0-working-agreement.md)
- [Documentation handbook](docs/zettelkasten.md)

## Build

```sh
cargo run
```
