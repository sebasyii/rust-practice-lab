# 026: Graceful Shutdown

## Goal

Stop async work when a shutdown signal arrives.

Concepts: `cancellation`, `shutdown signals`, `task supervision`

## What To Build

Run a ticking loop that exits cleanly on a oneshot shutdown signal.

## Public API

Implement exactly this public API:

- `pub async fn run_until_shutdown(shutdown: oneshot::Receiver<()>, tick: Duration) -> usize`

## Input And Output Behavior

Follow the behavior asserted in `tests/basic.rs`. Return `Option` or `Result` for missing data and recoverable errors instead of panicking.

## Rules

- Use tokio::select! to wait for either a tick or shutdown.
- Return the number of completed ticks.
- Do not leak background tasks.

Forbidden constructs: `unsafe`, `unwrap`

## Tests To Run

```bash
cargo fmt --check
cargo clippy -p p026_graceful_shutdown --all-targets -- -D warnings
cargo test -p p026_graceful_shutdown
```

## Stretch Goals

- Add a supervisor that waits for several worker tasks to stop.
