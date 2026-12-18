# 1a Template: `status.rs`

`#template` · [Phase 1](1-phase-cpu.md) · next [1b](1b-priority.md)

The signatures are suggestions. You have the final say.

As built, `vitality` is split into `health` and `satiety` (hunger: 1 is full).
Survival is the weakest of health, satiety and shelter. See the
[code map](1m-code-map.md).

## Outline

```rust
//! @file status.rs
//! @brief A dwarf's embodied state (V2 section 4.1).

/// @brief A value guaranteed to lie in [0, 1].
/// Hint: keep the field private so only the constructor can build one.
pub struct Unit(/* f32 */);

/// @brief Read the number back out. Needed by priority.rs.
pub fn get(self) -> f32;

/// @brief Build a Unit from a raw float.
/// @param raw Any f32, including NaN.
/// @return Your choice: clamp, or refuse with Option.
/// Hint: check what f32::clamp does with NaN.
pub fn new(raw: f32) -> Option<Self>;

/// @brief The kinds of need. All compete at once; declaration order is not priority.
/// Hint: derive Clone, Copy, Debug, PartialEq, Eq. `need as usize` can index an array.
pub enum Need { /* Survival, Belonging, Standing, Surplus */ }

/// @brief Every need, in index order. Hint: `impl Need { pub const ALL: [Need; 4] = ...; }`
pub const ALL: [Need; 4];

/// @brief Number of needs. Hint: `Need::ALL.len()`, so it cannot drift from the list.
pub const NEED_COUNT: usize;

/// @brief One value of type T for each need, indexed by Need instead of by usize.
/// Hint: derive Clone, Copy, Debug, PartialEq; the derive adds a matching bound on T.
/// Generics walkthrough: [1f](1f-generics.md).
/// Weights, urgencies and any later per-need table become PerNeed<f32>.
pub struct PerNeed<T>(/* [T; NEED_COUNT] */);

/// @brief Build every entry from the need it belongs to.
/// @param f Called once per need, in index order.
/// Hint: wrap `std::array::from_fn(|i| f(Need::ALL[i]))`. A `match` on Need with no
/// `_` arm inside `f` stops compiling when a need is added: that is your reminder.
pub fn from_fn(f: impl FnMut(Need) -> T) -> Self;

/// @brief Read or write one entry by need.
/// Hint: implement `std::ops::Index<Need>` and `IndexMut<Need>`. This is your first
/// trait implementation with an associated type (`Output`).
impl<T> Index<Need> for PerNeed<T> { /* ... */ }

/// @brief One dwarf's numeric state.
/// Fields: health, satiety, shelter_security, kinship_belonging,
/// reciprocity_standing (all Unit) and liquid_currency (unbounded).
/// Hint: derive Clone, Copy, Debug, PartialEq. No heap data.
/// Currency is floored at 0 for now (no debt): `max(0.0)`, not `min`.
pub struct Status { /* ... */ }

/// @brief The default dwarf: healthy and broke. Write `Default` by hand;
/// `#[derive(Default)]` would give health 0.0, a dead dwarf.
impl Default for Status { /* ... */ }

/// @brief A dwarf with chosen values, for tests and for spawning.
/// @param raw_* Raw floats, passed through Unit::new. Decide what NaN does:
/// panic, clamp, or return Option/Result.
pub fn new(health: f32, satiety: f32, shelter: f32, belonging: f32, standing: f32, currency: f32) -> Self;

/// @brief How well one need is currently met.
/// @param need The need to read.
/// @param temperament Fixed traits of this dwarf. Only the halfmark is used here.
/// @return 1 is fully met, 0 is fully deprived.
/// Survival has two fields: consider the weaker one.
/// Surplus must map unbounded currency into [0, 1], for example c / (c + k),
/// with k = temperament.surplus_halfmark (above 0, so c / (c + k) is never 0 / 0).
/// Hint: match on need with no `_` arm, so a new need will not compile until handled.
pub fn level(&self, need: Need, temperament: &Temperament) -> Unit;
```

### `temperament.rs`: what a dwarf is, not how it is doing

State (`Status`) changes every tick. Temperament is fixed per dwarf: its weights, its
sense of "enough money" and its interrupt thresholds. It does no
work; it is a bundle of settings passed into `level`, `urgency` and `interrupted`.
Giving every dwarf the same one is your "switch it off" control (rule 4 of
[research direction](5-research-direction.md)).

```rust
//! @file temperament.rs
//! @brief Fixed per-dwarf traits. Plain data, no behaviour beyond validation.

/// @brief How much one dwarf cares about each need.
/// Hint: a newtype over PerNeed<f32>, or a type alias if you validate elsewhere.
pub struct Weights(/* PerNeed<f32> */);

/// @brief When the survival interrupt starts and stops, as deficits (1 - level).
/// release must be below enter. Enforce it in the constructor.
pub struct Interrupt { /* enter, release */ }

/// @brief One dwarf's fixed traits.
/// Fields: weights, interrupt, surplus_halfmark (above 0).
/// Hint: a validating `new` that returns Result, and a `Default` for the shared dwarf.
/// A newborn has a surplus weight near 0; a greedy dwarf a high halfmark.
pub struct Temperament { /* ... */ }
```

Generics for `PerNeed`: [1f](1f-generics.md). Adding a need later: see [1e](1e-macros.md) for generating the list from one place.

Later (not now): halfmark drifting with wealth, one valuation per currency, believed
vs. true balance, signed debt. See
[per-dwarf traits](../inferences/per-dwarf-trait-dec-15-2026.md).

Weights are a trait of the dwarf, not of its state: they live in `Temperament`
and are used by [1b](1b-priority.md).
Somatic values get their own type in milestone 1.5.

## Basic tests (yours)

- Values below 0 and above 1 are handled as you decided.
- NaN never ends up inside a `Unit`.
- The survival level follows the weakest of health, satiety and shelter.
- More currency never lowers the surplus level.
- Zero currency gives surplus level 0, and negative input is floored to 0.
- A bigger halfmark gives a lower surplus level for the same currency.
- `Need::ALL` has no duplicates, and each need's `as usize` equals its position.
- `PerNeed::from_fn` visits every need once, in order; indexing returns what was stored.

## Questions to think about

- What can `Copy` types do that `Vec` cannot?
- Why can `f32` not derive `Eq` or `Ord`? This returns in the planner.
