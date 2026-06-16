# 025: Async Chat Server

## Goal

Model chat fanout with Tokio broadcast channels.

Concepts: `broadcast channels`, `multiple clients`, `message fanout`

## What To Build

Create a hub that lets multiple subscribers receive chat messages.

## Public API

Implement exactly this public API:

- `pub struct ChatHub`
- `pub struct ChatMessage { pub user: String, pub text: String }`
- `pub fn ChatHub::new(capacity: usize) -> ChatHub`
- `pub fn ChatHub::subscribe(&self) -> broadcast::Receiver<ChatMessage>`
- `pub fn ChatHub::send(&self, user: impl Into<String>, text: impl Into<String>) -> Result<usize, broadcast::error::SendError<ChatMessage>>`

## Input And Output Behavior

Follow the behavior asserted in `tests/basic.rs`. Return `Option` or `Result` for missing data and recoverable errors instead of panicking.

## Rules

- Use tokio::sync::broadcast.
- Do not store per-client mutable state in the hub.
- Let send failures propagate.

Forbidden constructs: `unsafe`, `unwrap`

## Tests To Run

```bash
cargo fmt --check
cargo clippy -p p025_async_chat_server --all-targets -- -D warnings
cargo test -p p025_async_chat_server
```

## Stretch Goals

- Add a TCP adapter around ChatHub.
