# 009: Vec Filtering

## Goal

Filter and summarize vectors without losing track of ownership.

Concepts: `Vec`, `loops`, `iterators`, `filtering`

## What To Build

Implement reusable helpers for numeric and string filtering.

## Public API

Implement exactly this public API:

- `pub fn evens(values: &[i32]) -> Vec<i32>`
- `pub fn positive_sum(values: &[i32]) -> i32`
- `pub fn long_words<'a>(words: &'a [&'a str], min_len: usize) -> Vec<&'a str>`

## Input And Output Behavior

Follow the behavior asserted in `tests/basic.rs`. Return `Option` or `Result` for missing data and recoverable errors instead of panicking.

## Rules

- Borrow input slices instead of taking ownership.
- Return newly collected vectors for filtered output.
- Do not clone strings for long_words.

Forbidden constructs: `unsafe`, `unwrap`

## Tests To Run

```bash
cargo fmt --check
cargo clippy -p p009_vec_filtering --all-targets -- -D warnings
cargo test -p p009_vec_filtering
```

## Stretch Goals

- Add a retain_in_place version that mutates a Vec.
