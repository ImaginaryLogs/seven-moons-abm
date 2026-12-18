# 1l Plan: a controller that adjusts choices

`#template` · previous [1k](1k-economy-scenarios.md) · builds on [1j](1j-jepa-scratchpad.md)

The learned layer adds a bounded correction to what the hardcoded layer says.
Choices come first; thoughts, beliefs, trust and interrupts follow one at a time.

## First results (step 1, the table)

**Out of date:** these were measured before hunger was split from health and
before death. Run them again before relying on them.

`agent/mind/controller.rs` and `experiments/experiment.rs`. Trained on seeds 1 to 200, tested on 1001 to
1030, 200 ticks. Change in mean total urgency; lower is better.

| Scenario | Limit 0.02 | 0.05 | 0.1 |
|---|---|---|---|
| `default` | +0.1% | -1.7% | -5.3% |
| `lonely-friends` | +0.9% | +5.7% | +7.7% |
| `asocial` | -19% | -25% | -25% |

One shared table serves all dwarves in a scenario.

**Why `lonely-friends` got worse.** The table compares actions taken in different
circumstances. With 50 or more coins, `Trade` was chosen at a mean of 106 coins
on tick 7, and `ShareSurplus` at 83 coins on tick 11. Richer and earlier means
less urgency, so `Trade` looked better. The controller then traded far more,
which turns bonds monetary for good.

| Change (limit 0.05) | `default` | `lonely-friends` | `asocial` |
|---|---|---|---|
| None | -1.7% | +5.7% | -25% |
| Finer coin buckets | -2.4% | -13% | -24% |
| All training actions random | +0.8% | -14% | +16% |

Neither change is a safe fix, and both were tried on the test seeds.

**Forced-choice training** (`train_forced`): the world is cloned at a decision,
each action is forced in its own copy, and each is compared with `Forage` from
that same state. Tested on seeds 2001 to 2030:

| Scenario | Limit 0.02 | 0.05 | 0.1 |
|---|---|---|---|
| `default` | +0.9% | -2.1% | -4.6% |
| `lonely-friends` | -4.4% | -3.9% | -13% |
| `asocial` | -16% | -25% | -28% |

The coarse table is still shared by all dwarves. The training measures one forced
action followed by the planner, but the controller then biases every decision.

## Where it can help

The planner already finds the cheapest 3-step path under its own assumptions, so
a correction only helps where those are wrong:

| The planner ignores | So it may |
|---|---|
| Decay | Act too late on a need that is slowly falling |
| Anything past 3 steps | Spend coins it will want later |
| How bonds change | Undervalue keeping a friend |
| What others will do | Count on a deal that will not happen |

If a controller cannot beat no controller on these, stop there.

## Outline

```rust
/// @brief Extra cost for taking `action` here. Negative means preferred.
pub trait Controller {
    fn bias(&self, seen: &Observation, action: Action) -> f32;
}

/// @brief Always 0: today's dwarves.
pub struct NoController;
```

Edge cost becomes `max(0, step_cost + clamp(bias, -limit, limit))`. It must not go
below 0, or the search can stop at a path that is not the cheapest. Start with
`limit = 0.05`, small beside a step's urgency.

## Training, simplest first

For each decision, record the outcome `G`: total urgency summed over the next
20 ticks. Lower is better.

| Step | Controller | Learns |
|---|---|---|
| 1 | Table | Mean `G` for each coarse context and action |
| 2 | Linear model | The same from the raw state |
| 3 | Head on JEPA | The same from the latent state |

`bias = G(context, action) - mean G(context)`, then clamped.

- Some actions must be random while collecting data. An action never tried has
  no estimate.
- `G` reflects the weights you chose. The controller learns to satisfy them, not
  to want something new.
- Step 1 needs no JEPA, so it shows whether there is anything to gain.

## Test

Same scenarios and seeds, with `limit = 0` and `limit > 0`. Report mean total
urgency and how often the bias changed the chosen action. Train and report on
different seeds.

## Yours to decide

- Is the horizon for `G` a trait, so that some dwarves are more patient?
- Should one controller serve all dwarves, or each learn alone?
