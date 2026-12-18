# 1f Guide: generics for `PerNeed<T>`

`#guide` · [Phase 1](1-phase-cpu.md) · used with [1a](1a-status.md)

A toy type, so your own code stays yours. It stores one value per colour.

```rust
#[derive(Clone, Copy)]
enum Color { Red, Green }

impl Color {
    const ALL: [Color; 2] = [Color::Red, Color::Green];
}

#[derive(Debug, Clone, Copy, PartialEq)] // derive adds `T: Debug`, `T: Clone`... itself
struct PerColor<T>([T; 2]); // T is a parameter, like a C++ template argument

impl<T> PerColor<T> { // `impl<T>` declares T, then `PerColor<T>` uses it
    fn from_fn(mut f: impl FnMut(Color) -> T) -> Self {
        PerColor(std::array::from_fn(|i| f(Color::ALL[i])))
    }
}

impl<T> std::ops::Index<Color> for PerColor<T> {
    type Output = T; // the trait asks you to name what indexing returns
    fn index(&self, c: Color) -> &T { // same as &Self::Output
        &self.0[c as usize]
    }
}
```

## Reading it

| Piece | Meaning | Closest thing you know |
|---|---|---|
| `struct PerColor<T>` | One definition, a family of types | C++ `template<class T> struct`; Python `Generic[T]` |
| `impl<T> PerColor<T>` | Methods for every `T`. The first `<T>` introduces the name | Out-of-class template member definition |
| `PerColor<f32>` vs `PerColor<bool>` | Two separate compiled types | Template instantiation (monomorphisation): no runtime cost, unlike Python |
| `impl FnMut(Color) -> T` | Any closure taking a colour, giving a `T` | `std::function`, but resolved at compile time |
| `type Output = T` | An associated type: the trait's own blank to fill in | `using` member typedef in a C++ trait |

## Bounds: say what `T` must be able to do

Unlike a C++ template, Rust checks the generic body **once**, with only what you
promised. If the body needs more, you must say so.

```rust
impl<T: Copy> PerColor<T> {            // inline form
    fn get(&self, c: Color) -> T { self.0[c as usize] } // copies out: needs Copy
}

impl<T> PerColor<T> where T: std::ops::Add<Output = T> + Copy { // `where` form
    fn sum(&self) -> T { self.0[0] + self.0[1] }
}
```

- Without `T: Copy`, `self.0[c as usize]` by value is an error: moving out of an
  array behind a reference. Returning `&T` needs no bound (that is `Index`).
- Methods can live in separate `impl` blocks with different bounds. `sum` exists
  only when `T` can be added. That is a feature, not a mistake.
- Read the error: "the trait bound `T: Copy` is not satisfied" names the fix.

## Hints for `PerNeed<T>`

1. **Struct.** One field, an array of `T` whose length is your count. The length
   must be a constant: `[T; NEED_COUNT]` works if `NEED_COUNT` is a `const`.
2. **Does `from_fn` need `T: Copy`?** Try without it. `std::array::from_fn` builds
   each entry in place, so it does not. The compiler will tell you if you are wrong.
3. **`from_fn` and `Need::ALL`.** The array version hands you an index `i`. Turn it
   into a need with `Need::ALL[i]`. The closure you take is `FnMut`, so a caller
   may keep a counter.
4. **`Index` and `IndexMut`.** `IndexMut` extends `Index`, so write `Index` first and
   reuse its `Output`. Convert with `need as usize`: this is why `Need` derives `Copy`.
5. **Derives.** `#[derive(Clone, Copy, Debug, PartialEq)]` on `PerNeed<T>` works for
   `PerNeed<f32>` automatically. For a `T` that lacks one, the derived impl simply
   does not exist.
6. **`f32` and `Eq`.** `PerNeed<f32>` can be `PartialEq` but never `Eq`. This is the
   question from 1a, returning.
7. **Weights.** If you wrap `PerNeed<f32>` in a newtype, the newtype is where
   validation (no negatives, no NaN) goes. A bare alias cannot validate.

## Two things to try, then look at the error

- Build `PerColor::<String>::from_fn(...)` and call `.get(...)`. Why does it not compile?
- Add a third `Color` but leave `[T; 2]`. Which line breaks first, and why is that good?

## Const generics: a later step

`struct PerNeed<T, const N: usize>([T; N])` makes the length a parameter too, so one
type could serve any enum. You do not need it: one enum, one length. It becomes
useful at milestone 1.5, where [1-phase-cpu](1-phase-cpu.md) lists const generics.

## Basic tests (yours)

- Indexing returns what `from_fn` stored for that need.
- `PerNeed<f32>` and `PerNeed<bool>` both build from the same code.
- Writing through `IndexMut` changes one entry and leaves the rest.

## Questions to think about

- Why can the compiler check `impl<T> PerColor<T>` without seeing any `T`?
  What does C++ do instead?
- Where would a missing bound surface in C++: at the definition or at the call?
