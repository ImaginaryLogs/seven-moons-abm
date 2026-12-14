# 1 Phase: CPU only

`#phase`

Safe Rust. Take the milestones in order; each leaves a program that runs.

| Milestone | Files (`src/`) | Rust you learn | Done when |
|---|---|---|---|
| 1.1 State | `lib.rs`, `status.rs`, `priority.rs`, `action.rs` | Structs, enums, `match`, `Copy`, tests | Gates pick the right tier |
| 1.2 Planning | `graph.rs`, `planner.rs` | Ownership, borrowing, traits, generics, closures | A budgeted A* finds a plan |
| 1.3 World | `trace.rs` (with CSV output), `world.rs`, `main.rs` | Iterators, `fold`, `Result` | Tier 1 scarcity overrides Tier 4, with a full trace |
| 1.4 Framing | `framing.rs`, `belief.rs` | Exhaustive matching, state machines | AB and BA give different graphs |
| 1.5 Cognition | `somatic.rs`, `scratchpad.rs`, `tom.rs` | Const generics, arrays, arenas | Hysteresis, recovery lag and crystallisation are visible |
| 1.6 Macros | a new `macros` crate | `macro_rules!`, then a derive macro | A struct derives its struct-of-arrays form |
| 1.7 Threads | `world.rs` | `std::thread::scope`, `Send`, `Sync`, then `rayon` | Same seed, same result, for any thread count |
| 1.8 JEPA | `logger.rs`, `nn.rs` | File I/O, slices, numerics | See below |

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

- A starving agent with money still chooses survival.
- The planner never expands more nodes than its budget.
- Two runs with one seed produce identical traces.

Next: [2 AVX2](2-phase-avx2.md)
