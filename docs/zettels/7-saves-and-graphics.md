# 7 Saves and graphics

`#phase`

The simulation owns the state. Saves and views only read it, so neither can change
a run.

| When | Work | Done when |
|---|---|---|
| 1.3 | Glyph view in the terminal, one character per dwarf | You can watch a tick |
| After 1.3 | Versioned save and load (`serde`) | A loaded world continues exactly like an unsaved one |
| After 1.4 | Default worlds: seed plus settings | Each preset runs from one command |
| Later | Graphical viewer (`macroquad` or `bevy` are candidates) | Runs separately from the simulation |

- A save holds the format version, seed, random generator state, tick, all
  dwarf state, objects, offers, relationships and rules.
- Saves can later serve as [distributed](4-phase-distributed.md) checkpoints.
