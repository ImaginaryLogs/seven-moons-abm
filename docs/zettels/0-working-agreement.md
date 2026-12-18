# 0 Working agreement

`#process`

The aim is education first, research second.

| Task | Owner |
|---|---|
| Source code | You (Claude encourages) |
| Templates and outlines | Claude, in `docs/` only |
| Type signatures | Claude may suggest and hint; you decide |
| Basic tests | You (Claude encourages) |
| Repetitive tests (tables, sweeps, scalar against SIMD or GPU) | Claude |
| Other tests when you say you are exhausted | Claude |
| Other code when you say you are exhausted | Claude |

## Comment style

Templates use Doxygen-style tags (`@brief`, `@param`, `@return`). In C++ these are
real Doxygen. In Rust, `///` comments are read by rustdoc, which expects Markdown
and prints the tags as plain text. Keeping the tags or switching to headings such
as `# Arguments` is your call.

## Loop for each file

1. Read its template.
2. Write the types and signatures.
3. Write two or three basic tests and watch them fail (`cargo test`).
4. Write the bodies.
5. Run `cargo fmt` and `cargo clippy`, then ask for review.
