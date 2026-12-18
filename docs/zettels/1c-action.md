# 1c Template: `action.rs`

`#template` · previous [1b](1b-priority.md) · next [1g](1g-planner.md) · [Phase 1](1-phase-cpu.md)

The signatures are suggestions. You have the final say.

An action is split in two: its identity (a plain tag) and its effect (a row in a
table). `apply` joins them. Nothing here chooses an action; the planner does that
later, using [1b](1b-priority.md)'s `score` on the result of `apply`.

## Outline

```rust
//! @file action.rs
//! @brief Symbolic actions and their effect on state. Pure functions and one table.

use crate::status::{EmbodiedState, Status};

/// @brief What an agent can do. A bare tag: no data inside the variants.
/// Start small: Forage, Rest, BuildShelter, ShareSurplus, Trade.
/// Hint: derive Clone, Copy, Debug, PartialEq, Eq, like `Need`. `#[repr(u8)]` keeps it
/// one byte, which matters once the tag is copied to a GPU.
pub enum Action { /* ... */ }

/// @brief Every action, in index order. Same pattern as `Need::ALL`.
/// Hint: `strum::EnumCount` as for `Need`, so the count cannot drift from the list.
pub const ALL: [Action; Action::COUNT];

/// @brief One value of type T for each action, indexed by Action.
/// Hint: this is `PerNeed<T>` again with a different key. Copy the pattern first;
/// see [1f](1f-generics.md) for whether one generic type can serve both keys.
pub struct PerAction<T>(/* [T; Action::COUNT] */);

/// @brief What one action changes, and what it needs first.
/// Fields: one signed change per embodied state (health, satiety, shelter,
/// belonging, standing, currency) and `min_currency`, the balance required to attempt it.
/// Hint: derive Clone, Copy, Debug, PartialEq. A `PerEmbodied<f32>` would repeat the
/// PerNeed pattern a third time: plain named fields are fine until you want it.
/// Changes are added to the current value, then `Status::new` clamps the result.
pub struct Effect { /* ... */ }

/// @brief The effect of every action. Edit numbers here, not in `apply`.
/// Hint: a `const` of type PerAction<Effect>, written with `PerAction::new([...])`.
/// This table is the only place a balance decision lives (see questions below).
pub const EFFECTS: PerAction<Effect>;

/// @brief Why an action could not be applied.
/// Variants to start: InsufficientCurrency { needed: f32, have: f32 }.
/// Hint: derive Debug, PartialEq; implement Display and Error as in `StatusError`.
/// Do not use `f32` in a variant you want to compare with `Eq`.
pub enum ActionError { /* ... */ }

/// @brief Compute the state after an action.
/// @param status State before. Taken by value; the caller keeps their copy.
/// @param action The action taken.
/// @return The new state, or the reason it is impossible.
/// Steps: look up `EFFECTS[action]`, check `min_currency`, add each change to the
/// matching field, build the result with `Status::new` so clamping is reused.
/// Hint: `Status::from_fn(|e| status.get(e) + effect.change(e))` is the shape, but
/// from_fn cannot fail; decide where NaN is handled.
pub fn apply(status: Status, action: Action) -> Result<Status, ActionError>;
```

## Needed from `status.rs` first

- A way to read one field by `EmbodiedState`, for example `Status::get(&self, EmbodiedState) -> f32`.
  `from_fn` writes by state; `apply` needs the matching read.
- `Status` derives `Copy` (all its fields already are), so `apply` can take it by value
  and the caller keeps theirs.

## Basic tests (yours)

- Foraging raises satiety and never past 1.
- Resting raises health, but not for a starving dwarf.
- Trading with too little currency returns an error and no state.
- The original `Status` is unchanged after `apply`.
- An action whose changes are all 0 returns an equal `Status`.

## Repetitive tests (Claude writes these)

- Every action applied to every sample status (full, empty, mixed): the result
  never contains NaN, every unit is in [0, 1], currency is at least 0.
- Every action with `min_currency` above the balance fails; at exactly the
  balance it succeeds. Compare across a sweep of balances.
- `EFFECTS` has an entry for each `Action::ALL` entry, in index order.
- Applying then scoring: with equal weights, an action that only raises one need
  scores above 0 against the starting state, and one that only lowers it below 0.

## Action choice and the interrupt

While the survival interrupt is active, only actions that raise survival are
considered. That filter needs no stored metadata: apply the action and compare
`level(after, Survival)` with `level(before, Survival)`. It belongs in the planner,
not here (see the note in [1b](1b-priority.md)).

## Questions to think about

- Fixed changes are the simplest model. A forage yield that depends on the
  environment needs a context argument in `apply`. What would you change in the
  signature, and which tests break?
- `Trade` and `ShareSurplus` involve a second dwarf. For now they change only this
  dwarf's currency and standing. What does that leave out?
- Do actions take time? A duration field in `Effect` would let the planner prefer
  fast actions; leave it out until the planner exists.
- Why does the effect table sit in a `const` and not in a `match`? Think of tuning
  without recompiling, and of copying the table to a GPU.

As built, `apply_with` takes `Means` (bond, skills, what is on offer), which
answers the first question above.

Next: the planner, [1g](1g-planner.md).
