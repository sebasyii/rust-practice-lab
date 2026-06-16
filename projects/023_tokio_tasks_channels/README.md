# 023: Tokio Tasks and Channels

## Goal

Coordinate an async producer and consumer with an mpsc channel.

Concepts: `Tokio tasks`, `mpsc`, `worker coordination`

## What To Build

Send numbers through a channel from a spawned task and sum them in the receiver.

## Public API

Implement exactly this public API:

- `pub async fn sum_with_channel(numbers: Vec<u32>) -> u32`
- `pub async fn collect_messages(messages: Vec<String>) -> Vec<String>`

## Input And Output Behavior

Follow the behavior asserted in `tests/basic.rs`. Return `Option` or `Result` for missing data and recoverable errors instead of panicking.

## Rules

- Use tokio::spawn for the producer side.
- Use tokio::sync::mpsc for communication.
- Close the channel by dropping all senders.

Forbidden constructs: `unsafe`, `unwrap`

## Tests To Run

```bash
cargo fmt --check
cargo clippy -p p023_tokio_tasks_channels --all-targets -- -D warnings
cargo test -p p023_tokio_tasks_channels
```

## Stretch Goals

- Add multiple worker tasks that process jobs concurrently.
