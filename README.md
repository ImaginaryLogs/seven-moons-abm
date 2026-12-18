# Dwarves under the Seven Moons ABM

> Mga duwende sa ilalim ng pitong buwan. 

![Rust](https://img.shields.io/badge/Rust-2024_edition-000000?logo=rust&logoColor=white)
![Status](https://img.shields.io/badge/status-in_development-yellow)
![Phase](https://img.shields.io/badge/phase-1_CPU_only-blue)
![AVX2](https://img.shields.io/badge/AVX2-planned-lightgrey)
![CUDA](https://img.shields.io/badge/CUDA-planned-lightgrey?logo=nvidia&logoColor=white)

An agent-based model of agents (dwarves, or *tao*), built from the bottom up on psychology. Built with both heuristic and neuro-symbolic AI in mind.

> Inspiration comes from Dwarf Fortress, and the story of Bakunawa. He eats six of the seven moons because of his hunger. A frightened world agreed to bang drums. Such act and such culture in society holds a large amount of shared value. Wonder what we can learn from them?

**Current state:** a working CPU simulation. Dwarves plan, form relationships,
trade, grow stressed, starve and die. Numbers are placeholders, so results show
how the mechanisms behave, not how people do.

## Run

```sh
cargo run -- list                                  # the 22 scenarios
cargo run -- watch --scenario famine               # watch it in the terminal
cargo run -- csv 42 80                             # decisions as CSV (seed, ticks)
cargo run -- social 42 80 --scenario village       # signals between dwarves
cargo run -- symbols 42 80 --scenario lonely-friends
cargo run --release -- learn 1 200 --scenario asocial
cargo test
```

Switches: `--no-framing`, `--no-scratchpad`, `--no-market`, `--no-exposure`,
`--no-stress`, `--no-death`.

Plots need [uv](https://docs.astral.sh/uv/):

```sh
cargo run --release -- export
uvx marimo edit --sandbox analysis/dwarves.py
```

## The model

| Part | In short |
|---|---|
| Body | Health, hunger, shelter, stress |
| Needs | Survival, belonging, standing, surplus, all competing |
| Choice | Budgeted search over five actions |
| Social | Frames and trust between pairs; Bayesian belief about the other's type |
| Economy | A noticeboard for meals and repairs; coins only move between dwarves |
| World | Meals that spoil, houses that outlast owners, a berry patch that empties |
| Learning | Scratchpad symbols and a table that biases choices; JEPA is planned |

## Known limits

- Dwarves act in id order, so dwarf 0 gets first pick in a shortage.
- Exposure alone kills nobody, because resting heals faster than cold hurts.
- Unsold food piles up in some market scenarios.
- There is no map: objects have no position.

## Purpose

1. **Education first:** Rust, functional control flow, metaprogramming, parallel
   programming (threads, AVX2, CUDA) and distributed programming.
2. **Research second:** how shared values and decision behaviour emerge under scarcity, such as [order effects in choices](docs/inferences/i4-order-effects.md).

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
│   ├── main.rs            command line
│   ├── lib.rs             module list
│   ├── agent/
│   │   ├── body/          status, temperament, urgency, stress
│   │   └── mind/          actions, planner, beliefs, scratchpad, controller
│   ├── world/             tick loop, objects, scenarios, trace
│   │   └── economy/       market
│   ├── experiments/       experiments and export
│   └── view/              terminal view
├── analysis/              marimo notebook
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
- [Code map](docs/zettels/1m-code-map.md)
- [Architecture and implementation plan V2](docs/architecture-v2.md)
- [Synthesis and related literature](docs/synthesis-rrl.md)
- [Terms and metaphors](docs/networks/names.md)
- [Definitions: mind, persona, spirit, soul](docs/inferences/definitions.md)
- [Research direction](docs/zettels/5-research-direction.md)
- [Working agreement](docs/zettels/0-working-agreement.md)
- [Documentation handbook](docs/zettelkasten.md)
