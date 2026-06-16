# 001: Variables and Functions

## Goal

Practice small functions, immutable and mutable bindings, and explicit return values.

Concepts: `functions`, `let`, `mut`, `integer types`, `return values`

## What To Build

Implement small numeric helpers that make ownership-free Rust syntax feel familiar.

## Public API

Implement exactly this public API:

- `pub fn add(left: i32, right: i32) -> i32`
- `pub fn double(value: i32) -> i32`
- `pub fn ordered_pair(left: i32, right: i32) -> (i32, i32)`
- `pub fn increase(value: &mut i32, amount: i32)`

## Input And Output Behavior

Follow the behavior asserted in `tests/basic.rs`. Return `Option` or `Result` for missing data and recoverable errors instead of panicking.

## Rules

- Use ordinary functions and local bindings.
- Use a mutable reference only for increase.
- Do not use unwrap, panic, macros, or unsafe.

Forbidden constructs: `unsafe`, `unwrap`

## Tests To Run

```bash
cargo fmt --check
cargo clippy -p p001_variables_and_functions --all-targets -- -D warnings
cargo test -p p001_variables_and_functions
```

## Stretch Goals

- Add tests for negative numbers and equal ordered pairs.
