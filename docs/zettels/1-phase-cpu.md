# 1 Phase: CPU only

`#phase`

Safe Rust. Take the milestones in order; each leaves a program that runs.

| Milestone | Files (`src/`) | Rust you learn | Done when | State |
|---|---|---|---|---|
| 1.1 State | `agent/body/`, `agent/mind/action.rs` ([1f](1f-generics.md) for generics) | Structs, enums, `match`, `Copy`, tests | Urgency and the survival interrupt behave | Built |
| 1.2 Planning | `agent/mind/graph.rs`, `planner.rs` ([1g](1g-planner.md)) | Ownership, borrowing, traits, generics, closures | A budgeted A* lowers weighted urgency, with a swappable need policy | Built |
| 1.3 World | `world/`, `main.rs` | Iterators, `fold`, `Result` | A starving dwarf drops surplus for survival, with a full trace | Built |
| 1.4 Framing | `agent/mind/framing.rs`, `belief.rs` ([1h](1h-framing.md)) | Exhaustive matching, state machines | AB and BA give different graphs | Built |
| 1.5 Cognition | `agent/body/somatic.rs`, `agent/mind/scratchpad.rs`, `tom.rs` | Const generics, arrays, arenas | Hysteresis, recovery lag and crystallisation are visible | Stress and scratchpad built; no `tom.rs` |
| 1.6 Macros | a new `macros` crate, [1e](1e-macros.md) | `macro_rules!`, then a derive macro | A struct derives its struct-of-arrays form | Not started |
| 1.7 Threads | `world/world.rs` | `std::thread::scope`, `Send`, `Sync`, then `rayon` | Same seed, same result, for any thread count | Not started |
| 1.8 JEPA | `logger.rs`, `nn.rs` | File I/O, slices, numerics | See below | Table controller only |

Beyond these milestones there is now a [market](1k-economy-scenarios.md), death,
objects and a [learned bias](1l-controller.md).

## Coming from Python and C++

| Rust | Closest thing you know |
|---|---|
| Move by default | `std::move`, but the compiler rejects later use |
| `&T` and `&mut T` | References, with many readers or one writer |
| Trait | Go interface or C++ concept, implemented explicitly |
| `enum` with data | `std::variant`, with `match` checking every case |
| Iterator chain | Generator expression, compiled to a loop |

## 1.8 JEPA: Rust first, PyTorch as the fallback

1. Log transitions from the rule-based agents (V2 section 7 lists the tuple).
2. Train in Rust. `burn` and `candle` are candidates; writing backpropagation by
   hand is the longer lesson.
3. Accept the model if it beats the baseline "next state equals current state" on
   held-out data and the latent variance does not collapse.
4. Set a time limit before you start. If it runs out, train in PyTorch.
5. Either way, export weights as a flat `f32` file and run a scalar forward pass
   in `nn.rs`. Phases 2 and 3 speed up that pass.

## Tests to write yourself

- A starving dwarf with money still chooses survival.
- The planner never expands more nodes than its budget.
- Two runs with one seed produce identical traces.

Next: [2 AVX2](2-phase-avx2.md)
