# 2 Phase: AVX2

`#phase` · previous [1](1-phase-cpu.md) · next [3](3-phase-gpu.md)

GPU work starts only after this phase is finished.

| Milestone | Work | Done when |
|---|---|---|
| 2.1 Baseline | Benchmark the scalar forward pass and tick | You have numbers to beat |
| 2.2 Layout | Struct-of-arrays, using the derive from 1.6 | Scalar results are unchanged |
| 2.3 Kernels | Dot product, then matrix multiply, decay, gates (`std::arch`) | Matches scalar within a tolerance |
| 2.4 Dispatch | `is_x86_feature_detected!` with a scalar fallback | Runs on a CPU without AVX2 |
| 2.5 Combine | SIMD kernels inside threaded ticks | Speed-up is measured |

## What to learn

- `#[target_feature(enable = "avx2,fma")]` and why calling such a function can
  require `unsafe`.
- Write a `// SAFETY:` comment on every `unsafe` block stating what makes it sound.
- Remainder loops for lengths that are not a multiple of 8.
- Fused multiply-add and a different summation order change rounding, so compare
  with a tolerance rather than equality.

## Tests

You: one kernel against its scalar twin. Claude: the sweep over lengths 0 to 33.
