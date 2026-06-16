# 014: CSV Summary

## Goal

Parse CSV records and compute count, total, and average.

Concepts: `csv`, `serde`, `simple stats`, `external crates`

## What To Build

Read records with category and amount columns, then return summary stats.

## Public API

Implement exactly this public API:

- `pub struct Record { pub category: String, pub amount: f64 }`
- `pub struct Summary { pub count: usize, pub total: f64, pub average: f64 }`
- `pub fn summarize_reader<R: Read>(reader: R) -> Result<Summary, csv::Error>`

## Input And Output Behavior

Follow the behavior asserted in `tests/basic.rs`. Return `Option` or `Result` for missing data and recoverable errors instead of panicking.

## Rules

- Use the csv crate rather than splitting lines by comma.
- Use serde Deserialize for records.
- An empty CSV should return zero count, total, and average.

Forbidden constructs: `unsafe`, `unwrap`, `panic`

## Tests To Run

```bash
cargo fmt --check
cargo clippy -p p014_csv_summary --all-targets -- -D warnings
cargo test -p p014_csv_summary
```

## Stretch Goals

- Add per-category totals.
