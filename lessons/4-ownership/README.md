# 4 - Scope and Ownership

Rust's memory model: ownership, borrowing, and slices.

## Sections

1. **Scope and ownership**: a value drops when its owner leaves scope; passing it to a function moves it.
2. **Copy vs. move**: stack values (`i32`) are copied, heap values (`String`) are moved.
3. **Returning ownership**: a function can hand ownership back by returning the value.
4. **References and borrowing**: `&` borrows without taking ownership.
5. **Mutable references**: `&mut` allows modifying a borrowed value, one borrower at a time.
6. **Dangling references**: the compiler rejects references to dropped data; return the owned value instead.
7. **Slices**: borrow part of a collection (`&s[0..5]`) without copying.

## Run

```
cargo run
```
