# 016: Iterator Report

## Goal

Build a small report with iterator chains that stay readable.

Concepts: `iterator chains`, `readability`, `aggregation`

## What To Build

Aggregate sales records into totals, averages, and regional totals.

## Public API

Implement exactly this public API:

- `pub struct Sale`
- `pub struct Report`
- `pub fn build_report(sales: &[Sale], high_value_threshold: u32) -> Report`
- `pub fn region_totals(sales: &[Sale]) -> HashMap<String, u32>`

## Input And Output Behavior

Follow the behavior asserted in `tests/basic.rs`. Return `Option` or `Result` for missing data and recoverable errors instead of panicking.

## Rules

- Use iterator adapters where they improve clarity.
- Do not hide complex logic inside one unreadable chain.
- Return zero average for empty input.

Forbidden constructs: `unsafe`, `unwrap`

## Tests To Run

```bash
cargo fmt --check
cargo clippy -p p016_iterator_report --all-targets -- -D warnings
cargo test -p p016_iterator_report
```

## Stretch Goals

- Add top_region with deterministic tie-breaking.
