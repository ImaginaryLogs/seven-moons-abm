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

The strict priority stack is an assumption too, so keep the decision policy
swappable (a trait).

## Analysis pipeline

Rust writes one CSV row per decision (seed, tick, agent, state, action). Python in
`analysis/` reads it. Python never feeds back into a run.

Question to test: [i4](../inferences/i4-order-effects.md)
