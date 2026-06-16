# 004: String Lengths

## Goal

Work with borrowed strings and return borrowed data without cloning.

Concepts: `String`, `&str`, `borrowing`, `lifetimes`, `cloning`

## What To Build

Implement helpers that inspect strings while preserving ownership.

## Public API

Implement exactly this public API:

- `pub fn byte_lengths(words: &[&str]) -> Vec<usize>`
- `pub fn longest<'a>(words: &'a [&'a str]) -> Option<&'a str>`
- `pub fn is_blank(input: &str) -> bool`

## Input And Output Behavior

Follow the behavior asserted in `tests/basic.rs`. Return `Option` or `Result` for missing data and recoverable errors instead of panicking.

## Rules

- Do not allocate Strings unless the return type requires ownership.
- Return None for an empty input slice.
- Use trim for blank-string detection.

Forbidden constructs: `unsafe`, `unwrap`, `unnecessary clone`

## Tests To Run

```bash
cargo fmt --check
cargo clippy -p p004_string_lengths --all-targets -- -D warnings
cargo test -p p004_string_lengths
```

## Stretch Goals

- Add a unicode_scalar_lengths function using chars().count().
