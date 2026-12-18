# 1e Template: `needs!` macro

`#template` · [Phase 1](1-phase-cpu.md) · milestone 1.6 · used with [1a](1a-status.md)

The signatures are suggestions. You have the final say.

Do [1a](1a-status.md) with plain `PerNeed` first. Return here at milestone 1.6 and
replace the hand-written enum and list. The aim is one place to edit when a need
is added.

## What it should remove

| Written by hand in 1a | Drift risk |
|---|---|
| `enum Need` variants | Variant added, list not updated |
| `Need::ALL` | Order differs from the discriminants |
| `NEED_COUNT` | Literal differs from the list |
| `index()` | Match misses a variant |

It does **not** generate `Status` fields. Survival reads two fields and the others
read one, so that mapping stays in `level`, where the compiler checks it.

## Outline

```rust
//! @file needs.rs (or a `macros` crate, see 1.6)
//! @brief Declare the needs once.

/// @brief Declare the Need enum and everything derived from its variant list.
/// @param $name Variant identifiers, in index order.
/// @generates `pub enum Need`, `Need::ALL`, `NEED_COUNT`, `Need::index`.
/// Hint: `macro_rules! needs { ($($name:ident),+ $(,)?) => { ... } }`.
/// Repetition `$( ... )+` appears once per generated piece.
/// Counting trick: `[$(Need::$name),+].len()` is a constant expression.
/// Hint: the enum needs `#[derive(Clone, Copy, Debug, PartialEq, Eq)]` inside the macro.
macro_rules! needs { /* ... */ }

needs! { Survival, Belonging, Standing, Surplus }
```

Write it in three small steps, running `cargo expand` or `cargo test` after each:

1. Generate only the enum.
2. Add `ALL`.
3. Add `NEED_COUNT` and `index()`.

Install the viewer with `cargo install cargo-expand`; it prints what your macro
produced, which is the best way to debug one.

## Basic tests (yours)

- `Need::ALL.len() == NEED_COUNT`.
- `Need::ALL[n].index() == n` for every `n`.
- The 1a tests still pass with the hand-written enum deleted.

## Questions to think about

- Why does `macro_rules!` work on tokens and not on values? What can it not check?
- When is a derive macro better than `macro_rules!`? The next 1.6 task uses one.
- Where must the macro be defined relative to its first use in the file?
