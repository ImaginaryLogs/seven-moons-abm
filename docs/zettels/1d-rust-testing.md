# 1d Guide: testing in Rust

`#guide` · [Phase 1](1-phase-cpu.md) · used with [1a](1a-status.md)

## Where tests live

| Kind | Place | Can see | Closest in pytest or Go |
|---|---|---|---|
| Unit test | `mod tests` at the bottom of the file | Private items too | `_test.go` in the same package |
| Integration test | `tests/name.rs` beside `src/` | Only `pub` items of a library crate | A `tests/` folder |

## Shape of a test

A toy type, so your own code stays yours:

```rust
pub struct Percent(u8);

impl Percent {
    pub fn new(raw: u32) -> Self {
        Percent(raw.min(100) as u8)
    }

    pub fn get(&self) -> u8 {
        self.0
    }
}

#[cfg(test)] // compiled only for tests
mod tests {
    use super::*; // bring the file's items into scope

    #[test] // every test needs this, or it never runs
    fn caps_at_100() {
        // Arrange, act, assert.
        let p = Percent::new(250);
        assert_eq!(p.get(), 100);
    }

    #[test]
    fn floats_need_a_tolerance() {
        let x = 0.1_f32 + 0.2;
        assert!((x - 0.3).abs() < 1e-6, "got {x}");
    }
}
```

| Tool | Use |
|---|---|
| `assert!`, `assert_eq!`, `assert_ne!` | Checks; `assert_eq!` needs `PartialEq` and `Debug` |
| `#[should_panic]` | The test passes only if the code panics |
| `-> Result<(), E>` on a test | Lets you use `?` inside it |

## Running

| Command | Runs |
|---|---|
| `cargo test` | Tests of the current package |
| `cargo test caps` | Tests whose name contains `caps` |
| `cargo test -- --nocapture` | Also shows `println!` output |
| `cargo test --manifest-path status/Cargo.toml` | A separate crate in `status/` |

A crate in its own folder is not tested by `cargo test` at the root unless the root
`Cargo.toml` lists it under `[workspace]` `members`. Then use `cargo test -p status`
or `cargo test --workspace`.

## Reading a failed build

Fix the first error, then rebuild: later ones often follow from it.
`rustc --explain E0369` describes any error code.

## Habits

- One behaviour per test, named after it.
- Build values through the public constructor.
- Test the edges: below, at and above each bound, and NaN for floats.
