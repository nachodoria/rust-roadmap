# 2 - Guessing Game

A number-guessing CLI, following the Rust Book tutorial project.

## Sections

1. **Setup**: the `rand` external crate, declared in `Cargo.toml`, generates the secret number.
2. **Game loop**: `loop` repeats until a `break`.
3. **Read input**: `let mut` string that `read_line` appends into.
4. **Parse input**: shadowing retypes `guess` to `u32`; `match` on the `Result` retries on bad input.
5. **Compare**: `cmp` returns an `Ordering`, handled exhaustively with `match`.

## Run

```
cargo run
```
