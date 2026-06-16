# 003: FizzBuzz with Match

## Goal

Solve FizzBuzz with tuple matching instead of a long if/else chain.

Concepts: `tuple matching`, `String`, `ranges`, `branching`

## What To Build

Return FizzBuzz labels for single values and inclusive ranges.

## Public API

Implement exactly this public API:

- `pub fn fizzbuzz(value: u32) -> String`
- `pub fn fizzbuzz_range(start: u32, end: u32) -> Vec<String>`

## Input And Output Behavior

Follow the behavior asserted in `tests/basic.rs`. Return `Option` or `Result` for missing data and recoverable errors instead of panicking.

## Rules

- Use match on a tuple of divisibility conditions.
- Return an empty vector when start is greater than end.
- Do not print from library functions.

Forbidden constructs: `unsafe`, `unwrap`

## Tests To Run

```bash
cargo fmt --check
cargo clippy -p p003_fizzbuzz_match --all-targets -- -D warnings
cargo test -p p003_fizzbuzz_match
```

## Stretch Goals

- Let callers configure the fizz and buzz divisors.
