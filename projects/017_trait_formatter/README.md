# 017: Trait Formatter

## Goal

Use traits to make formatting behavior swappable.

Concepts: `traits`, `trait bounds`, `polymorphism`

## What To Build

Define a Formatter trait and implement several simple formatters.

## Public API

Implement exactly this public API:

- `pub trait Formatter { fn format(&self, value: &str) -> String; }`
- `pub struct UppercaseFormatter`
- `pub struct PrefixFormatter`
- `pub fn format_all<F: Formatter>(formatter: &F, values: &[&str]) -> Vec<String>`

## Input And Output Behavior

Follow the behavior asserted in `tests/basic.rs`. Return `Option` or `Result` for missing data and recoverable errors instead of panicking.

## Rules

- Use a trait instead of an enum for formatting behavior.
- Do not mutate input strings.
- Keep implementations small and predictable.

Forbidden constructs: `unsafe`, `unwrap`

## Tests To Run

```bash
cargo fmt --check
cargo clippy -p p017_trait_formatter --all-targets -- -D warnings
cargo test -p p017_trait_formatter
```

## Stretch Goals

- Add a generic Report<T: Formatter> type.
