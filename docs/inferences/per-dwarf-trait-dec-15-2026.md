Can you help describe priority.rs in more detail

  Listed 1 directory, ran 1 shell command

status.rs answers how is this dwarf doing? priority.rs answers how much does that bother them, and would this change help? It doesn't choose actions; the planner does that later.

┌─────────────┬──────────────────────────────────────────────────┐
│    Piece    │               Question it answers                │
├─────────────┼──────────────────────────────────────────────────┤
│ Weights     │ How much does this dwarf care about each need?   │
├─────────────┼──────────────────────────────────────────────────┤
│ urgency     │ How pressing is one need? (1 - level)^curve      │
├─────────────┼──────────────────────────────────────────────────┤
│ urgencies   │ The same for all four, multiplied by the weights │
├─────────────┼──────────────────────────────────────────────────┤
│ score       │ Did a change reduce the total?                   │
├─────────────┼──────────────────────────────────────────────────┤
│ interrupted │ Is survival bad enough to override everything?   │
└─────────────┴──────────────────────────────────────────────────┘

Example

A dwarf has survival 0.3, belonging 0.5, standing 0.9 and surplus 0.5:

┌───────────────────────────────────────────────┬─────────────────────┬─────────────────────────┐
│                    Change                     │    Score, equal     │ Score, survival weight  │
│                                               │       weights       │            3            │
├───────────────────────────────────────────────┼─────────────────────┼─────────────────────────┤
│ Forage (survival to 0.5)                      │ 0.24                │ 0.72                    │
├───────────────────────────────────────────────┼─────────────────────┼─────────────────────────┤
│ Share a meal (survival to 0.4, belonging to   │ 0.29                │ 0.55                    │
│ 0.7)                                          │                     │                         │└───────────────────────────────────────────────┴─────────────────────┴─────────────────────────┘
                                                                                                 Two dwarves in the same state choose differently because they care differently.
                                                                                                 The interrupt

It works like a thermostat. With entry at a deficit of 0.7 and release at 0.4, a deficit of 0.55 keeps whatever state you were already in. That's why interrupted takes was_active.

Before you start

priority.rs can't use status.rs yet. It needs:
- pub on Unit::new, Status::new and level
- a way to read the number inside a Unit
- a Status::new that accepts values                                                                - a list of all four needs in order, for building arrays

Then write Weights, urgency, urgencies, score and interrupted, in that order. I added the examples and that order to 1b-priority.md; its tables make ready-made tests.

> There's a reason why I wanted optional for survival_test, I want the default state of a dwarf to be healthy and broke with no passed value. Those with instantiated value will inherit them. For debt, this goes further to what a dwarf should know: should they have a total perfect knowledge of their accounting? If they are broke and indebt, some real humans continue to go forward in real studies. What to make of this counter-intutive behavior, a limitation or change?

1 skill available

Defaults first

You're right to want a dwarf that's healthy and broke by default, and I misjudged Option there. Rust has no default arguments, so there are two common idioms:

┌────────────────────────┬──────────────────────────────────────────┬──────────────────────────┐
│         Idiom          │                Looks like                │        Fits when         │
├────────────────────────┼──────────────────────────────────────────┼──────────────────────────┤
│ Default trait with     │ Status { liquid_currency: 20.0,          │ A few fields are         │
│ struct update          │ ..Default::default() }                   │ overridden by name       │
├────────────────────────┼──────────────────────────────────────────┼──────────────────────────┤
│ Option parameters      │ new(Some(0.3), None, ..) with            │ You want one constructor │
│                        │ unwrap_or(default) inside                │                          │
└────────────────────────┴──────────────────────────────────────────┴──────────────────────────┘

The first is the more idiomatic. A toy version:
```rust
struct Lantern { oil: f32, lit: bool }
impl Default for Lantern {
    fn default() -> Self { Lantern { oil: 1.0, lit: false } }
}
let a = Lantern::default();
let b = Lantern { oil: 0.2, ..Default::default() }; // b.lit is false
```
Write Default by hand. #[derive(Default)] would give vitality 0.0, a dead dwarf. Fields that are     vate to the module can only be overridden inside it, so you may need a builder method or two. Debt and what a dwarf knows at it as a change to the model, not a limitation. The behaviour is real, and it tells you thney held" isn't what drives satisfaction. A student in debt keeps studying because of:                                                                                                       xpected future income                                                                            ccess to credit
- support from family, which in this model is belonging and standing, as in utang na loob      ifferent weights: the debt matters less to them than other needs                                                                                                                               of that is separate from the balance. So debt shouldn't just make surplus very low; it should
enter the model in three stages:                                                                                                                                                                Now (milestone 1.1): floor currency at zero, so "broke" is the bottom. That also fixes the bwhere deep debt looked like satisfaction. No debt yet.                                           Later: signed balance, with debts as relationships between dwarves. That fits the knowledge-milestone 1.4 and is where utang na loob belongs. Studying then costs money now for a better     future, which needs a skill or expected-income value that doesn't exist yet.
3. Knowledge: a dwarf shouldn't have perfect accounting. Keep the true balance and the dwarf's believed balance separate. Belief changes only when they check, earn or spend. Mental accounting and avoiding bad financial news (the "ostrich effect") are candidate mechanisms. They're from my memory, so check the sources before adopting them, as your own rule 1 requires.

Hunger is different: a dwarf feels that directly, so survival can stay accurate.

Want me to write this up as a note, with debt added to the plan?

> Additionally, should dwarves have a fixed DEFAULT_SURPLUS_HALFMARK? A newborn dwarf may have no conception of money, while greedy dwarves may have a higher one. Different dwarves have differenct currencies also, how would that go into the mix?

No: make it a per-dwarf trait. It's the same idea as the weights: a dwarf's own temperament, not its current state. The model's heterogeneous agents (synthesis, section 2) depend on this.

What varies

┌────────────────┬───────────────────────────────────────────────┬──────────────────────────────┐
│      What      │                    Example                    │             When             │
├────────────────┼───────────────────────────────────────────────┼──────────────────────────────┤
│ Halfmark       │ A greedy dwarf is only half satisfied at 500  │ Fixed per dwarf now          │
│                │ coins, a modest one at 20                     │                              │
├────────────────┼───────────────────────────────────────────────┼──────────────────────────────┤
│ Weight on      │ A newborn has no concept of money, so the     │ Fixed per dwarf now; learned │
│ surplus        │ weight is ~0                                  │  later                       │
├────────────────┼───────────────────────────────────────────────┼──────────────────────────────┤
│ Halfmark over  │ People adapt: what felt rich becomes ordinary │ Later, as a slowly rising    │
│ time           │                                               │ reference point              │
└────────────────┴───────────────────────────────────────────────┴──────────────────────────────┘
                                                                                             A newborn is best modelled as a weight near zero that experience raises once coins start buying
food. That fits the "money as lossy compression" idea, and nothing about money is coded in at birth.
Simon's aspiration levels and the hedonic treadmill (aspirations adapting to wealth) are the sources I'd check.

One trap: a halfmark of 0 gives 0 / 0, which is NaN at zero coins. Require it to be above zero.     
Where it lives
                                                                                                    Not in Status, which is state. Group the fixed per-dwarf values in one struct (I'd call it
Temperament). It would hold the need weights, the surplus halfmark, the urgency curve and the
interrupt thresholds. Then level and urgency receive it. Using the same temperament for every dwarf is your "switch it off" control.

Multiple currencies

┌───────────────────────────────────────────────────┬───────────────────────┐
│                      Option                       │        Verdict        │
├───────────────────────────────────────────────────┼───────────────────────┤
│ One shared number                                 │ Fine for now          │
├───────────────────────────────────────────────────┼───────────────────────┤
│ Fixed-size array of holdings, indexed by currency │ The right shape later │
└───────────────────────────────────────────────────┴───────────────────────┘
                                                                                                  With an array, each dwarf has its own valuation of each currency, so wealth is the sum of amount
times value to that dwarf. A currency nobody accepts is worth nothing to them. It's fixed-size, so
no HashMap, which keeps the AVX2 and GPU ports easy. Trade between currencies then becomes a real interaction.

For phase 1: one currency, and one Temperament for all dwarves with the halfmark in it. Everything else waits.

This changes the level signature in 1a and moves Weights in 1b. Want me to update those, and add notes for debt, temperament and currencies?