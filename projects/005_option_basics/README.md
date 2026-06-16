# 005: Option Basics

## Goal

Represent missing values explicitly and handle them without panics.

Concepts: `Option`, `Some`, `None`, `safe fallback`

## What To Build

Implement small helpers that return or consume Option values.

## Public API

Implement exactly this public API:

- `pub fn first_even(values: &[i32]) -> Option<i32>`
- `pub fn last_char(input: &str) -> Option<char>`
- `pub fn discounted_cents(cents: u32, discount_percent: Option<u8>) -> u32`

## Input And Output Behavior

Follow the behavior asserted in `tests/basic.rs`. Return `Option` or `Result` for missing data and recoverable errors instead of panicking.

## Rules

- Do not unwrap Options.
- Treat None as no discount.
- Clamp discount percentages above 100 to 100.

Forbidden constructs: `unsafe`, `unwrap`, `expect`

## Tests To Run

```bash
cargo fmt --check
cargo clippy -p p005_option_basics --all-targets -- -D warnings
cargo test -p p005_option_basics
```

## Stretch Goals

- Add a parse_optional_u32 helper that returns Option<u32>.
