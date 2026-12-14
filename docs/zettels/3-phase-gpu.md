# 3 Phase: GPU

`#phase` · previous [2](2-phase-avx2.md) · next [4](4-phase-distributed.md)

Main path: kernels in C++ CUDA, called from Rust.

| Milestone | Work | Done when |
|---|---|---|
| 3.0 Toolkit | Install the CUDA toolkit for WSL, without a Linux display driver | `nvcc` compiles a sample |
| 3.1 FFI | `build.rs` with the `cc` crate, one `extern "C"` function | Rust calls a kernel |
| 3.2 Safe wrapper | Own device buffers in a type that frees them in `Drop` | No `unsafe` outside the wrapper |
| 3.3 JEPA | Batched forward pass | Matches scalar; batch size against speed is plotted |
| 3.4 Agents | Somatic update, decay, gates, spatial hashing | A whole tick stage stays on the GPU |
| 3.5 Planner | Fixed-width frontier A* | Divergence and speed are measured |

## Interface rules

- Return error codes. No C++ exception may cross into Rust.
- Pass pointer and length together, with `#[repr(C)]` for shared structs.
- Make the GPU an optional Cargo feature, so CPU-only nodes still build.

## Side experiment: kernels in Rust

After 3.3, rewrite that one kernel in Rust and compare it with the C++ version.
See [the open questions](../inferences/i2-cuda-rust.md) first.
