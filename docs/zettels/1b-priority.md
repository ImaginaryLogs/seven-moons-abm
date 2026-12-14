# 1b Template: `priority.rs`

`#template` · previous [1a](1a-status.md) · next [1c](1c-action.md)

The signatures are suggestions. You have the final say.

## Outline

```rust
//! @file priority.rs
//! @brief Lexicographic priority gates. Pure functions, no mutation.

/// @brief The minimum level that satisfies each gated tier.
/// Surplus has no gate: it is what remains.
pub struct Thresholds { /* ... */ }

/// @brief Find the most urgent unmet tier.
/// @param status Current state, borrowed.
/// @param gates Thresholds to apply.
/// @return The first unmet tier, or Surplus if all are met.
/// Hint: Survival depends on two fields. Try it with if/else first, then as an
/// iterator over (tier, satisfied) pairs using find.
pub fn active_tier(status: &Status, gates: &Thresholds) -> Tier;
```

Phase 1 uses hard gates. The soft, somatic-modulated gates come in milestone 1.5.

## Basic tests (yours)

- Starving and rich gives `Survival`.
- A value exactly on a threshold does what you documented.
- Everything satisfied gives `Surplus`.

Claude can then write the table of all gate combinations.
