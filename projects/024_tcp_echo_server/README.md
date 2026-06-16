# 024: TCP Echo Server

## Goal

Accept TCP clients and echo bytes back asynchronously.

Concepts: `Tokio TCP`, `connection handling`, `io copy`

## What To Build

Run an echo server until a shutdown signal is received.

## Public API

Implement exactly this public API:

- `pub async fn run_echo_server(listener: TcpListener, shutdown: oneshot::Receiver<()>) -> io::Result<()>`

## Input And Output Behavior

Follow the behavior asserted in `tests/basic.rs`. Return `Option` or `Result` for missing data and recoverable errors instead of panicking.

## Rules

- Spawn one task per accepted connection.
- Use tokio::io::copy to echo bytes.
- Honor the shutdown signal without requiring another client connection.

Forbidden constructs: `unsafe`, `unwrap`

## Tests To Run

```bash
cargo fmt --check
cargo clippy -p p024_tcp_echo_server --all-targets -- -D warnings
cargo test -p p024_tcp_echo_server
```

## Stretch Goals

- Track active connection tasks and wait for them during shutdown.
