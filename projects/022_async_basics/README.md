# 022: Async Basics

## Goal

Write async functions and await timers under Tokio.

Concepts: `async functions`, `.await`, `timers`, `Tokio`

## What To Build

Implement small async helpers that wait, then return values.

## Public API

Implement exactly this public API:

- `pub async fn wait_and_add(left: u32, right: u32, delay: Duration) -> u32`
- `pub async fn collect_after_delays(items: Vec<(Duration, String)>) -> Vec<String>`

## Input And Output Behavior

Follow the behavior asserted in `tests/basic.rs`. Return `Option` or `Result` for missing data and recoverable errors instead of panicking.

## Rules

- Use tokio::time::sleep for delays.
- Do not block with std::thread::sleep inside async code.
- Preserve item order in collect_after_delays.

Forbidden constructs: `unsafe`, `unwrap`

## Tests To Run

```bash
cargo fmt --check
cargo clippy -p p022_async_basics --all-targets -- -D warnings
cargo test -p p022_async_basics
```

## Stretch Goals

- Run delays concurrently with join handles.
