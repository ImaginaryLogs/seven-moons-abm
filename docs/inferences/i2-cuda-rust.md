# i2 CUDA from Rust on this GPU

`#hardware` · checked 2026-12-15, recheck when you reach [phase 3](../zettels/3-phase-gpu.md)

- NVIDIA's CUDA Rust is experimental. `cuda-oxide` is its track closest to
  ordinary CUDA kernels.
- The GTX 1660 is compute capability 7.5. NVIDIA's announcement is reported to
  require 8.0, while later release notes list `sm_75` intrinsics. Whether the
  whole pipeline works on this card is unconfirmed.
- Release notes put `cuda-oxide` on stable Rust 1.99.1. This machine has 1.95.0.
- The community Rust-CUDA project (`cust` for the host side) is the other option.

Test with a tiny kernel before planning around either one.

Links: [sources](../sources/cuda-rust.md)
