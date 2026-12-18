# i1 Gaps in the V2 specification

`#spec` · working observations, to be decided by you

| Point | Issue | Needed by |
|---|---|---|
| "Admissible" heuristic (section 7) | A learned latent distance is not guaranteed to underestimate cost, so A* may return non-optimal plans | 1.8 |
| Fourth somatic value | `arousal_fatigue` is in the schema, but no update rule is given | 1.5 |
| Exploration weight (section 5) | `max(0.5, 1.2 - 0.5 * dopamine)` never reaches 0.5 for dopamine in [0, 1] | 1.8 |
| Surprise (section 5) | The pseudocode compares with the context encoding; section 2.2 makes the EMA target encoder the training target | 1.8 |
| Tensor Cores (section 6.1) | The GTX 1660 has none | 3.3 |
| Strict priority order (sections 1 and 5) | Replaced by default with [weighted needs](../zettels/5-research-direction.md); goal states in the planner and JEPA must follow | 1.2 |
