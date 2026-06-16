# 020: Library Crate

## Goal

Design and document a small public API.

Concepts: `public API`, `docs`, `doc tests`, `API guidelines`

## What To Build

Create a Slug newtype with validation and doc-tested examples.

## Public API

Implement exactly this public API:

- `pub struct Slug`
- `pub fn Slug::new(input: &str) -> Option<Slug>`
- `pub fn Slug::as_str(&self) -> &str`
- `pub fn slugify(input: &str) -> Option<Slug>`

## Input And Output Behavior

Follow the behavior asserted in `tests/basic.rs`. Return `Option` or `Result` for missing data and recoverable errors instead of panicking.

## Rules

- Document all public items.
- Use a newtype instead of exposing raw String validation everywhere.
- Return None when input has no alphanumeric characters.

Forbidden constructs: `unsafe`, `unwrap`, `panic`

## Tests To Run

```bash
cargo fmt --check
cargo clippy -p p020_library_crate --all-targets -- -D warnings
cargo test -p p020_library_crate
```

## Stretch Goals

- Add TryFrom<&str> for Slug with a custom error.
