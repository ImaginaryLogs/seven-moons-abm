# 1c Template: `action.rs`

`#template` · previous [1b](1b-priority.md) · [Phase 1](1-phase-cpu.md)

The signatures are suggestions. You have the final say.

## Outline

```rust
//! @file action.rs
//! @brief Symbolic actions and their effect on state.

/// @brief What an agent can do.
/// Start small: for example Forage, Rest, BuildShelter, ShareSurplus, Trade.
pub enum Action { /* ... */ }

/// @brief Why an action could not be applied.
pub enum ActionError { /* ... */ }

/// @brief Compute the state after an action.
/// @param status State before; left unchanged.
/// @param action The action taken.
/// @return The new state, or the reason it is impossible.
/// Hint: take Status by value. Because it is Copy, the caller keeps theirs.
pub fn apply(status: Status, action: Action) -> Result<Status, ActionError>;
```

## Basic tests (yours)

- Foraging raises vitality and never past 1.
- Trading with too little currency returns an error.
- The original `Status` is unchanged after `apply`.

Templates for `graph.rs` and `planner.rs` come after milestone 1.1, so they can
follow the types you actually chose.
