# 1h Template: `framing.rs` and `belief.rs`

`#template` · previous [1g](1g-planner.md) · [Phase 1](1-phase-cpu.md) · milestone 1.4

The signatures are suggestions. You have the final say.

`framing.rs` answers "what kind of relationship is this now?". `belief.rs` answers
"what kind of dwarf do I think the other one is?". Both describe one dwarf's view
of one other dwarf, and neither needs the planner or `world.rs` yet.

## Mechanism

Source (V2 section 2.3): a price cue can turn a social relationship into a
transaction, and the order of cues matters. Studies to check before relying on
them (cited from memory): Gneezy and Rustichini 2000, "A Fine Is a Price";
Heyman and Ariely 2004, "Effort for Payment".

Switch off: a `framing_enabled` flag that leaves every relation `Unframed`.

A limit on what this shows: the table below makes order matter **by
construction**. That meets milestone 1.4, but it is not evidence for
[i4](../inferences/i4-order-effects.md) and bends rule 3 of
[5](5-research-direction.md).

## Outline: `framing.rs`

```rust
//! @file framing.rs
//! @brief The frame of one relationship and how signals change it. No beliefs here.

/// @brief What one dwarf does towards another.
/// RequestFavor, ShareSurplus, QuotePrice, Leave.
/// Separate from `Action` until the planner can aim an action at someone.
pub enum Signal { /* ... */ }

/// @brief The basis of a relationship.
/// Unframed (no history), SocialNorm, MonetaryNorm, DefensiveExit.
pub enum Frame { /* ... */ }

/// @brief One directed edge: how A sees the relationship with B.
/// Fields: frame, trust (Unit, starts at 0).
pub struct Relation { /* ... */ }

/// @brief The relation after a signal. Pure: same input, same output.
/// Hint: `match (self.frame, signal)` with no `_` arm, so a new variant fails to
/// compile until you decide what it does.
pub fn after(self, signal: Signal) -> Relation;
```

### Transitions (placeholders, tune them)

| From \ Signal | RequestFavor, ShareSurplus | QuotePrice | Leave |
|---|---|---|---|
| Unframed | SocialNorm, trust up | MonetaryNorm | DefensiveExit |
| SocialNorm | SocialNorm, trust up | MonetaryNorm, trust halved | DefensiveExit |
| MonetaryNorm | MonetaryNorm | MonetaryNorm | DefensiveExit |
| DefensiveExit | DefensiveExit | DefensiveExit | DefensiveExit |

Favour then price ends `MonetaryNorm` with some trust left. Price then favour ends
`MonetaryNorm` with none.

## Outline: `belief.rs`

```rust
//! @file belief.rs
//! @brief First-order belief about another dwarf's type, updated by Bayes' rule.

/// @brief Cooperative, Opportunistic, ScarcityStressed.
pub enum Archetype { /* ... */ }

/// @brief A probability for each archetype. Invariant: none negative, they sum to 1.
/// Hint: [f32; 3] behind a private field, indexed like PerNeed.
pub struct Belief { /* ... */ }

/// @brief Equal probability for every archetype.
impl Default for Belief { /* ... */ }

/// @brief P(signal | archetype, frame). A constant table.
/// For each archetype and frame, the values over all signals sum to 1.
/// Keep every entry above 0, or one signal can rule a type out for good.
pub fn likelihood(signal: Signal, who: Archetype, frame: Frame) -> f32;

/// @brief Posterior after seeing `signal` while the relation was in `frame`.
/// posterior(type) = prior(type) * likelihood / sum over types.
pub fn update(self, signal: Signal, frame: Frame) -> Belief;
```

Pass `update` the frame from **before** the signal.

If `likelihood` ignored `frame`, order could not matter: Bayes' rule multiplies
the likelihoods, and multiplication commutes. Any order effect in the belief comes
from the frame.

## Basic tests (yours)

- A favour, then a price, gives a different `Relation` from the reverse order.
- Nothing leaves `DefensiveExit`.
- A belief still sums to 1 after an update.
- With a likelihood that ignores the frame, both orders give the same belief.

## Repetitive tests (Claude writes these)

- Every frame and signal pair against the table.
- Trust stays in [0, 1] over long signal sequences.
- Every likelihood row is positive and sums to 1.
- Every pair of signals in both orders.

## Order to write it

1. `Signal`, `Frame`, `Relation` and `after`.
2. `Archetype`, `Belief` and its default.
3. `likelihood`, then `update`.
4. Add `pub mod framing; pub mod belief;` to `lib.rs` as each file appears.

## Later

- Oxytocin hysteresis and `AmbiguousTension` (milestone 1.5).
- Believed against true currency ([note](../inferences/per-dwarf-trait-dec-15-2026.md)),
  a different kind of belief from this one.
- Aiming signals from the planner at another dwarf.

## Questions to think about

- Why should `after` take `self` by value and return a new `Relation`?
- What would make an order effect arise without writing it into the table?
