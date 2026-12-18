# 1j Plan: JEPA planner and ontology scratchpad

`#template` · previous [1i](1i-scenarios.md) · [Phase 1](1-phase-cpu.md) · milestones 1.5 and 1.8

Sources: [V2](../architecture-v2.md) sections 2.2, 3.1, 5 and 7.

## First: what is there to learn?

`apply_with` already predicts an action's effect exactly. A model trained to copy
it learns a table we wrote. What a dwarf cannot compute is:

| Unknown | From |
|---|---|
| How much it loses this tick | `decay` |
| What others will send it | Other dwarves |
| How its bond changes | The planner holds it fixed over the horizon |

A learned model is worth building if it predicts these. Longer term, stop giving
dwarves `apply_with` and let them plan with the learned model alone. That is the
honest test of a world model, and the exact planner is its upper bound.

## Built so far

Steps A and B: `agent/mind/predictor.rs` and `scratchpad.rs`.

- The predictor is `RulebookPredictor` (effects table, average decay, no
  relationships), not the `ExactPredictor` first planned. An exact one is only ever
  wrong about decay, so no symbol would mean anything.
- A dwarf is surprised only when a bond changes what sharing gives, and clamping at
  1.0 often hides that. `lonely-friends` shows it.
- The planner takes crystallised chains. With 2000 expansions over 3 steps the
  search is already complete, so they matter only once the budget shrinks.
- Symbols are not shared between dwarves.

## Order

V2 mints proto-symbols from JEPA surprise, but the scratchpad (1.5) comes before
JEPA (1.8). Break the loop with a `Predictor` trait and a simple first version.

| Step | Work | Done when |
|---|---|---|
| A | `Predictor` trait and a first predictor | Traces are unchanged |
| B | `scratchpad.rs`, fed by that predictor's error | Symbols are minted, decay and are evicted |
| C | `logger.rs`: one row per transition | A file Python can read |
| D | Baselines: "nothing changes", `apply_with`, a linear model | Their held-out errors are known |
| E | `nn.rs` and the JEPA | It beats the best baseline without collapsing |
| F | Plug into the planner | Fewer expansions at equal or better outcomes |

## Predictor

```rust
/// @brief What a dwarf expects to happen. The planner and scratchpad both use it.
/// @return None when the action is impossible (too few coins).
pub trait Predictor {
    fn predict(&self, state: &Observation, action: Action) -> Option<Status>;
}
```

`Observation` holds the status, the bond with the target and its frame.

## Scratchpad (step B)

```rust
/// @brief Fields: context (coarse state bins), actions (up to 3), outcome delta,
/// weight, last_used.
pub struct ProtoSymbol { /* ... */ }

/// @brief Fixed size, no heap. Hint: [Option<ProtoSymbol>; N] with const generics.
pub struct Scratchpad<const N: usize> { /* ... */ }  // N = 24
```

| Operation | Rule |
|---|---|
| Surprise | Distance between predicted and observed `Status`, currency scaled |
| Mint | Surprise above `tau_novelty`; when full, replace the lightest |
| Reinforce | Same context and actions seen again: add weight |
| Decay | `w = w * exp(-lambda)` each tick; evict below `epsilon` |
| Crystallise | Above `theta_culture`: offer it to the planner as one multi-step action |

- Random decay alone causes some surprise. Set `tau_novelty` above the largest
  decay, or compare with the expected decay.
- V2 compiles symbols into a knowledge graph, which does not exist yet. A
  multi-step action is the smallest substitute.
- Sharing symbols between dwarves comes after one dwarf's scratchpad works.
- Switch off: `N = 0`.

## JEPA (steps C to F)

| Part | Start with |
|---|---|
| Input | 5 status values (log currency), frame, trust, action |
| Encoder, predictor | Small MLPs; latent 8, not V2's 32 to 64, for this small input |
| Target encoder | Moving average of the encoder |
| Loss | Prediction error plus [VICReg](../sources/vicreg.md) variance and covariance |
| Data | Several scenarios and seeds, with some random actions |

Random actions matter: today's dwarves mostly forage, so the log would say little
about sharing. There is also no way to earn coins, which limits it further.

Split training and held-out data by seed, not by row.

## In the planner

The planner already takes `heuristic`, now `|_| 0.0`.

1. **Heuristic first.** Latent distance to a satisfied state. It does not
   guarantee the cheapest plan ([i1](../inferences/i1-spec-gaps.md)), so compare
   its plan cost and expansions with `h = 0`.
2. **Then the model.** Replace `apply_with` in the search with `Predictor`. This
   needs a decoder from latent to `Status`, or a learned cost on the latent.

## Questions to settle

- One model for all dwarves, or one per archetype?
- May a dwarf use `apply_with` at all, or only what it has learned?
- How long before you fall back to PyTorch ([Phase 1](1-phase-cpu.md))?
