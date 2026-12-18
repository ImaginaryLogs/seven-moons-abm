# 5 Research direction

`#research`

## Decisions

- Agents are built bottom-up from psychological mechanisms.
- Quantum probability is a tool for analysing behaviour, not the decision engine.
- Other agent types (including built-in quantum ones) may be compared, alongside
  or apart from the phases.
- Analysis and plots are in Python: matplotlib and marimo notebooks.

## Rules for a mechanism

1. It names its psychological source.
2. It states a behaviour it should produce.
3. It does not code that behaviour directly.
4. It can be switched off, to measure what it contributes.

## Need policy

All needs compete at once. Each has an urgency that rises with its deficit, times
the dwarf's weight. Survival interrupts past a threshold. Sources:
[needs](../sources/needs.md).

The policy is an assumption, so keep it swappable (a trait) and compare:

| Policy | Tests |
|---|---|
| Strict layers | The V2 design as written |
| Weighted only | Whether an interrupt is needed at all |
| Weighted with interrupt | The default |

Start with equal weights and one curve, then vary one thing at a time. Somatic
state may later shift them, for example stress lowering the interrupt threshold.

## Analysis pipeline

Rust writes one CSV row per decision (seed, tick, agent, state, action). Python in
`analysis/` reads it. Python never feeds back into a run.

`cargo run --release -- export` writes the CSV files, and `analysis/dwarves.py`
plots them.

Question to test: [i4](../inferences/i4-order-effects.md)
