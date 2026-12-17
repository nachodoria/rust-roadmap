# 5 - Structs

Defining and using custom data types with structs and methods.

## Concepts

- Tuple structs (`Color`, `Point`) vs. classic named-field structs (`User`)
- Field init shorthand in constructor functions
- Struct update syntax (`..user1`) to copy remaining fields from another instance
- `#[derive(Debug)]` and the `{:?}` formatter
- Methods via `impl` blocks, including splitting methods across multiple `impl` blocks
- Methods taking extra parameters (`can_hold(&self, other: &Rectangle)`)

## Run

```
cargo run
```
