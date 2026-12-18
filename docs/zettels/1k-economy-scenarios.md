# 1k Plan: micro, meso and macro scenarios

`#research` · previous [1j](1j-jepa-scratchpad.md) · needs the noticeboard market

Questions: how much do information, skills and choice matter at each scale, and
how accurate is a dwarf's model?

## "Accurate" means two things

| Kind | Compare | Score |
|---|---|---|
| Inside the world: what a dwarf thinks against what is true | Belief against true type; predicted against observed state; expected against actual sale | Brier score or log loss; mean error |
| The world against real economies | Simulated patterns against published ones | Whether the pattern appears, and when it disappears |

The first can be measured exactly. The second only supports "this mechanism can
produce that pattern", not "people work this way".

## Needed first

Built so far: the market, coins that transfer, skills, hidden types (scripted
senders only) and death. Not built: a log of offers, neighbourhoods and
generated populations.

| Piece | Why | From |
|---|---|---|
| Market, food inventory, coins that transfer | No trade without them | All scales |
| Skills per dwarf (forage, build) | A reason to trade | All scales |
| Hidden true type per dwarf that drives its behaviour | Ground truth for beliefs | Micro |
| `likelihood` matched to what the types really do, or deliberately not | Separates a wrong model from too little data | Micro |
| A log of offers and deals | Prices and volumes | Micro |
| Neighbourhoods; dwarves signal only neighbours | `links` grows with pairs | Meso |
| Population generated from a seed ([1i](1i-scenarios.md)) | Too many to write by hand | Meso |

## Switches

Run each scenario across these, one change at a time.

| Factor | Off | On |
|---|---|---|
| Information | Partner chosen at random | Chosen by belief and trust |
| Skill | All equal | Varied, same average |
| Choice | Random affordable action | Planner |

Random choosers with a budget are the baseline to beat. In double auctions they
already reach high efficiency (Gode and Sunder 1993), so a market rule may
explain a result that looks like cleverness.

## Micro: 2 to 7 dwarves

One decision or one deal at a time.

| Scenario | Setup | Measure | Fails if |
|---|---|---|---|
| Two trades | A forager and a builder | Gains over not trading | No trade although both would gain |
| Cheat or share | One hidden opportunist among cooperators | Brier score over ticks | Beliefs do no better than the prior |
| Order of approach | Favour then price, and reverse | Share of accepted offers | No difference with framing on |
| Hungry seller | One dwarf near the survival interrupt | Price accepted | Need does not change the price |

## Meso: 20 to 150 dwarves

Groups, norms and local markets.

| Scenario | Setup | Measure | Fails if |
|---|---|---|---|
| Two villages | Few links between them | Price gap between villages | Gap is the same with no barrier |
| Reputation | Dwarves pass on what they believe | How fast an opportunist is avoided | Gossip changes nothing |
| Specialisation | Skills improve with use | Spread of work across dwarves | Everyone keeps doing everything |
| Norm spread | Scratchpad symbols are shared | Share of dwarves using one | No symbol outlives its inventor |

## Macro: 500 to 10,000 dwarves

Distributions only. Coins stay fixed.

| Scenario | Setup | Measure | Fails if |
|---|---|---|---|
| Wealth | Equal start | Gini over time | Skill off and on give the same curve |
| Shock | Forage yield halves for a while | Price, deaths of trade, recovery time | Recovery is instant |
| Monetised trade | Vary how much goes through the market | Trust and belonging against trade volume | No relation |
| Luck or skill | Many seeds, equal skill | Ensemble against time average of wealth | They agree |

Dwarves now die of starvation, but act in id order, so who survives a shortage
is decided by the loop. Fix that before reading macro results.

## Method

- State the expected result before running.
- At least 30 seeds; report the spread, not one run.
- Tune numbers on some seeds and report on others.
- Vary each placeholder (decay, effects, `tau_novelty`, bond) by half and double.
  A result that flips is about the number, not the mechanism.
- Analyse in Python from CSV ([5](5-research-direction.md)).

## Order

1. Market and skills, then **Two trades**.
2. Hidden types, then **Cheat or share**.
3. Random-chooser baseline.
4. The other micro scenarios. Move up a scale only when these behave.

The studies named here are from memory; check them before citing.
