# 002: If and Match

## Goal

Use conditionals and match expressions to classify values without panics.

Concepts: `if`, `else`, `match`, `Option`, `classification`

## What To Build

Implement branch-heavy helpers for scores, numbers, and weekday lookup.

## Public API

Implement exactly this public API:

- `pub fn is_even(value: i32) -> bool`
- `pub fn grade(score: u8) -> &'static str`
- `pub fn classify_number(value: i32) -> &'static str`
- `pub fn weekday_name(day: u8) -> Option<&'static str>`

## Input And Output Behavior

Follow the behavior asserted in `tests/basic.rs`. Return `Option` or `Result` for missing data and recoverable errors instead of panicking.

## Rules

- Use if or if/else for at least one function.
- Use match for weekday_name and classify_number.
- Return None for weekday values outside 1 through 7.

Forbidden constructs: `unsafe`, `unwrap`

## Tests To Run

```bash
cargo fmt --check
cargo clippy -p p002_if_and_match --all-targets -- -D warnings
cargo test -p p002_if_and_match
```

## Stretch Goals

- Add a leap-year classifier using match guards.
