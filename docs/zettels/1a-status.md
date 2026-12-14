# 1a Template: `status.rs`

`#template` · [Phase 1](1-phase-cpu.md) · next [1b](1b-priority.md)

The signatures are suggestions. You have the final say.

## Outline

```rust
//! @file status.rs
//! @brief An agent's embodied state (V2 section 4.1).

/// @brief A value guaranteed to lie in [0, 1].
/// Hint: keep the field private so only the constructor can build one.
pub struct Unit(/* f32 */);

/// @brief Build a Unit from a raw float.
/// @param raw Any f32, including NaN.
/// @return Your choice: clamp, or refuse with Option.
/// Hint: check what f32::clamp does with NaN.
pub fn new(raw: f32) -> Option<Self>;

/// @brief The four priority tiers, most urgent first.
/// Hint: deriving Ord follows declaration order, so Survival < Surplus.
pub enum Tier { /* Survival, Belonging, Standing, Surplus */ }

/// @brief One agent's numeric state.
/// Fields: physiological_vitality, shelter_security, kin_belonging_score,
/// reciprocity_standing (all Unit) and liquid_currency (unbounded).
/// Hint: derive Clone, Copy, Debug, PartialEq. No heap data.
pub struct Status { /* ... */ }
```

Somatic values get their own type in milestone 1.5.

## Basic tests (yours)

- Values below 0 and above 1 are handled as you decided.
- NaN never ends up inside a `Unit`.
- `Tier::Survival < Tier::Surplus`.

## Questions to think about

- What can `Copy` types do that `Vec` cannot?
- Why can `f32` not derive `Eq` or `Ord`? This returns in the planner.
