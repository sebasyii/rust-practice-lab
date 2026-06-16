# 013: Mini Grep

## Goal

Build a small grep-like search helper and CLI.

Concepts: `string search`, `files`, `case sensitivity`, `borrowing`

## What To Build

Search text or files for lines containing a query with optional case folding.

## Public API

Implement exactly this public API:

- `pub fn search<'a>(query: &str, contents: &'a str, case_sensitive: bool) -> Vec<&'a str>`
- `pub fn search_file(path: impl AsRef<Path>, query: &str, case_sensitive: bool) -> io::Result<Vec<String>>`

## Input And Output Behavior

Follow the behavior asserted in `tests/basic.rs`. Return `Option` or `Result` for missing data and recoverable errors instead of panicking.

## Rules

- Return borrowed lines when searching an in-memory string.
- Return owned lines when reading from a file.
- Do not print from library functions.

Forbidden constructs: `unsafe`, `unwrap`, `panic`

## Tests To Run

```bash
cargo fmt --check
cargo clippy -p p013_mini_grep --all-targets -- -D warnings
cargo test -p p013_mini_grep
```

## Stretch Goals

- Add an invert-match option.
