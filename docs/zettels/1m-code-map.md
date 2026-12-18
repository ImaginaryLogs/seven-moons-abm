# 1m Code map

`#guide` · [Phase 1](1-phase-cpu.md)

## Layout of `src/`

| Folder | Holds |
|---|---|
| `agent/body/` | What a dwarf is and how it is doing |
| `agent/mind/` | What it believes and how it chooses |
| `world/` | The place it lives, the tick loop and the scenarios |
| `experiments/` | Running experiments and exporting data |
| `view/` | The read-only terminal view |

| File | What it does |
|---|---|
| `agent/body/status.rs` | Health, satiety, shelter, belonging, standing, coins |
| `agent/body/temperament.rs` | Fixed traits: weights, interrupt thresholds |
| `agent/body/priority.rs` | Urgency and the survival interrupt ([1b](1b-priority.md)) |
| `agent/body/somatic.rs` | Stress, and damage from hunger and cold |
| `agent/mind/action.rs` | Actions and their effects ([1c](1c-action.md)) |
| `agent/mind/graph.rs`, `planner.rs` | Budgeted search ([1g](1g-planner.md)) |
| `agent/mind/framing.rs`, `belief.rs` | Relationships and beliefs ([1h](1h-framing.md)) |
| `agent/mind/predictor.rs`, `scratchpad.rs` | Surprise and proto-symbols ([1j](1j-jepa-scratchpad.md)) |
| `agent/mind/controller.rs` | Learned bias on choices ([1l](1l-controller.md)) |
| `world/world.rs` | The tick loop, death and estates |
| `world/object.rs` | Meals, houses and the berry patch |
| `world/economy/market.rs` | The noticeboard |
| `world/scenarios.rs` | The bank of starting worlds |
| `world/trace.rs`, `rng.rs` | CSV rows and seeded random numbers |
| `experiments/experiment.rs` | Trains and compares the controller |
| `experiments/export.rs` | Writes CSV for `analysis/` |

`lib.rs` groups the folders with `#[path]` and re-exports each file, so code
still writes `crate::status` rather than the folder path.

## One tick

1. Objects age: meals spoil, empty houses weather, the patch regrows.
2. Scripted and hidden-type signals are sent.
3. Each living dwarf in id order plans, acts, loses a little of each need and may die.
4. Payments and estates are settled, then signals from actions are sent.

Because step 3 runs in id order, dwarf 0 gets first pick of food and offers.

## Switches

| Switch | Set by |
|---|---|
| Market, exposure, stress, patch, planning cap, immortality | `Rules` |
| Framing, scratchpad | `set_framing`, `set_scratchpad` |
| Controller and its limit | `set_controller` |
