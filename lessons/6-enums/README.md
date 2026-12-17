# 6 - Enums

Enums and pattern matching. Covers Rust Book [ch06-01](https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html), [ch06-02](https://doc.rust-lang.org/book/ch06-02-match.html), and [ch06-03](https://doc.rust-lang.org/book/ch06-03-concise-control-flow-with-if-let.html).

## Sections

1. **Basic enums**: a value is exactly one of a fixed set of variants.
2. **Enums with data**: variants can carry data, with different types per variant.
3. **Mixed variants and methods**: unit, struct-like, and tuple variants in one enum; `impl` adds methods.
4. **match on enums**: must be exhaustive; patterns can bind inner data (`Quarter(state)`).
5. **Option<T>**: Rust's null alternative (`Some`/`None`); must be matched before use.
6. **Catch-all patterns**: `_` matches everything not listed.
7. **if let**: shorthand for a one-pattern `match`, with `else` as the catch-all.

## Run

```
cargo run
```
