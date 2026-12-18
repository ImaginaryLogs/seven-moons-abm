# 1b Template: `priority.rs`

`#template` · previous [1a](1a-status.md) · next [1c](1c-action.md)

The signatures are suggestions. You have the final say.

A weighted scheduler with a survival interrupt. Background:
[research direction](5-research-direction.md).

## Outline

```rust
//! @file priority.rs
//! @brief Weighted need urgency and the survival interrupt. Pure functions.

/// @brief Number of needs.
pub const NEED_COUNT: usize = 4;

use crate::temperament::{Interrupt, Temperament, Weights};

// Weights and Interrupt are defined in temperament.rs (see 1a). They are fixed
// per-dwarf traits, so the functions below read them from a Temperament.

/// @brief Lowest level that still raises urgency. Below it, urgency is capped at 1.
/// Why a floor: ln(0) is minus infinity, which would break `score`.
const EPS: f32 = 0.01;

/// @brief Urgency of one need before weighting.
/// @param level How well the need is met.
/// @return 0 when fully met, 1 at or below EPS: ln(max(level, EPS)) / ln(EPS).
/// Equal ratios cost the same: halving the level costs ln 2 / |ln EPS| anywhere above
/// the floor, so 0.2 to 0.1 hurts as much as 1.0 to 0.5.
pub fn urgency(level: Unit) -> f32;

/// @brief Weighted urgency of every need.
/// Hint: try std::array::from_fn.
/// @param t Supplies weights and the surplus halfmark for `level`.
pub fn urgencies(status: &Status, t: &Temperament) -> [f32; NEED_COUNT];

/// @brief Whether survival takes over this tick.
/// @param status Current state.
/// @param t Supplies the enter and release thresholds (t.interrupt).
/// @param was_active Result of the previous tick.
/// @return Between the two thresholds, the previous answer is kept.
pub fn interrupted(status: &Status, t: &Temperament, was_active: bool) -> bool;

/// @brief Value of moving from one state to another, across every need.
/// @return Total urgency before minus total urgency after. Positive is better.
/// Hint: iterator zip, map, sum.
pub fn score(before: &Status, after: &Status, t: &Temperament) -> f32;
```

While interrupted, only actions that raise the survival level are considered. That
filter belongs where actions are chosen, not here.

As built, `total_urgency` also counts the survival shortfalls behind the worst
one at a quarter weight. Without that, a dwarf with no roof sees no point in
eating.

## Basic tests (yours)

- A fully met need has zero urgency, whatever its weight.
- Doubling a weight doubles that urgency.
- Between the two thresholds, the interrupt keeps its previous value.
- With equal weights and equal starting levels, helping two needs beats helping one.

Claude can then write sweeps over levels and weights.

## What the file does

`status.rs` answers "how is this dwarf doing?". `priority.rs` answers "how much
does that bother them, and would this change help?". It chooses no action; the
planner does that at 1.2.

## Needed from `status.rs` first

- `pub` on `Unit::new`, `Status::new` and `level`.
- A way to read the number inside a `Unit`.
- A way for `Status::new` to take chosen values, for tests.
- A fixed list of all needs, in index order, such as an associated constant on `Need`.
- `level` taking `&Temperament`, and `temperament.rs` existing (see 1a).

Import with `use crate::status::{...};` and `use crate::temperament::{...};`.
Add `pub mod temperament;` and `pub mod priority;` to `lib.rs`.

## Worked example

Equal weights of 1, EPS 0.01. Urgency is `ln(level) / ln(0.01)`.

| Need | Level | Urgency |
|---|---|---|
| Survival | 0.3 | 0.261 |
| Belonging | 0.5 | 0.151 |
| Standing | 0.9 | 0.023 |
| Surplus | 0.5 | 0.151 |

| Change | Effect | Score, equal weights | Score, survival weight 3 |
|---|---|---|---|
| Forage | Survival 0.3 to 0.5 | 0.111 | 0.333 |
| Share a meal | Survival to 0.4, belonging to 0.7 | 0.136 | 0.261 |

The preferred action flips with the weights.

## Interrupt over five ticks

Enter at a deficit of 0.7, release at 0.4.

| Tick | Survival deficit | Interrupted |
|---|---|---|
| 1 | 0.50 | no |
| 2 | 0.75 | yes |
| 3 | 0.55 | yes (still above release) |
| 4 | 0.35 | no |
| 5 | 0.55 | no (still below enter) |

## Order to write it

1. `Weights` (in `temperament.rs`): decide whether negative or NaN weights can exist.
2. `urgency`: one line of arithmetic (`ln`, `max`).
3. `urgencies`: arrays and `std::array::from_fn`.
4. `score`: iterators.
5. `Interrupt` (in `temperament.rs`) and `interrupted`: state passed in and returned, not stored.

The two tables above make good tests. Compare floats with a tolerance.
