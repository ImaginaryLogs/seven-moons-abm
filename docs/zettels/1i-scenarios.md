# 1i Plan: scenarios as data

`#template` · previous [1h](1h-framing.md) · [Phase 1](1-phase-cpu.md) · see [7](7-saves-and-graphics.md)

Status: a plan. `src/world/scenarios.rs` holds the bank as Rust constants for now.

## Scenario or save

| | Scenario | Save |
|---|---|---|
| Holds | Starting dwarves and scripted events | Everything needed to continue |
| Written by | You, by hand | The program |
| Seed, policy, budget | Chosen at run time, so one scenario serves many runs | Stored |
| Generator states, tick, links, interrupt | None yet | Stored |

Keep them as two types. A trace should record the scenario name, its version and
the seed, which together reproduce a run.

## Format

| Format | For | Against |
|---|---|---|
| **TOML** (suggested) | Comments, easy to edit, `[[dwarf]]` lists read well | Clumsy when deeply nested |
| RON | Matches Rust types, including enums | Little support in Python |
| JSON | Python analysis reads it directly | No comments |
| CSV | Good for thousands of dwarves | Cannot hold events or metadata |

Use TOML with `serde` for scenarios. Python 3.11 reads it with `tomllib`. For
large populations, add a `[population]` table (count and ranges, drawn from the
seed) before reaching for CSV.

## File shape

`scenarios/favour-then-price.toml`:

```toml
version = 1
name = "favour-then-price"
about = "Dwarf 0 asks a favour of dwarf 1, then quotes a price."

[[dwarf]]
status = { health = 1.0, satiety = 0.9, shelter = 0.9, belonging = 0.8, standing = 0.8, currency = 0.0 }
# temperament is optional; left out means Temperament::DEFAULT

[[dwarf]]
status = { health = 1.0, satiety = 0.9, shelter = 0.9, belonging = 0.8, standing = 0.8, currency = 0.0 }

[[event]]
tick = 0
from = 0
to = 1
signal = "RequestFavor"

[[event]]
tick = 1
from = 0
to = 1
signal = "QuotePrice"
```

Named fields instead of arrays, so a reordered enum cannot silently move a number.

Scenarios now also carry `rules` (market, exposure, stress, patch) and skills
per dwarf. A file needs both.

## Loading

1. Deserialize into plain `DwarfSpec`-like structs with
   `#[serde(deny_unknown_fields)]`, so a misspelt key is an error.
2. Build through `Status::new`, `Weights::new`, `Interrupt::new` and
   `Temperament::new`. Do not derive `Deserialize` on those types: it would skip
   their checks.
3. Check the version, the dwarf ids in events, and that currency is finite.
4. Report the file and field in the error.

`Status::new` clamps out-of-range values without complaint. A loader should
probably reject them instead.

## Where files live

- `scenarios/*.toml` at the repository root.
- Built-ins compiled in with `include_str!`, so the program runs from any folder.
- `--scenario NAME` looks in the built-ins; `--scenario path.toml` reads a file.

## Steps

1. Add `serde` (with `derive`) and `toml`.
2. Make `Scenario` own its data (`String`, `Vec`) instead of `&'static`.
3. Write the loader, then move one scenario into a file. Test that it builds the
   same world as the constant: equal traces for one seed.
4. Move the rest, and delete the constants.
5. Write the name, version and seed into the trace.

## Later, for saves

`links` in `World` is a `BTreeMap` that can grow to one entry per ordered pair of
dwarves. That breaks the fixed-size rule in the
[atlas](../networks/seven-moons.md). Before phase 2, give each dwarf a fixed
number of neighbour slots.
