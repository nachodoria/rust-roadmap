# 4 - Scope and Ownership

Rust's core memory model: ownership, moves, borrowing, and slices.

## Concepts

- Scope and `drop` on scope exit
- Move semantics for heap data (`String`) vs. `Copy` for stack data (`i32`)
- Transferring ownership into and out of functions
- Borrowing with `&` (immutable references) and `&mut` (mutable references)
- Why dangling references are impossible: returning ownership instead
- The slice type (`&str`, `&[T]`) for referencing part of a collection

## Run

```
cargo run
```
