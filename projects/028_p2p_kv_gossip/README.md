# 028: P2P KV Gossip

## Goal

Model the state transition core for a gossip-based key-value store.

Concepts: `gossip`, `distributed key-value`, `conflict resolution`

## What To Build

Apply versioned gossip messages to a local key-value store.

## Public API

Implement exactly this public API:

- `pub struct GossipMessage { pub key: String, pub value: String, pub version: u64, pub origin_peer: String }`
- `pub struct KvStore`
- `pub fn KvStore::apply(&mut self, message: GossipMessage) -> bool`
- `pub fn KvStore::get(&self, key: &str) -> Option<&VersionedValue>`

## Input And Output Behavior

Follow the behavior asserted in `tests/basic.rs`. Return `Option` or `Result` for missing data and recoverable errors instead of panicking.

## Rules

- Only accept a message when its version is newer than the stored version.
- Keep origin_peer for debugging and loop prevention.
- Clearly state this is the state core, not a full production gossip system.

Forbidden constructs: `unsafe`, `unwrap`

## Tests To Run

```bash
cargo fmt --check
cargo clippy -p p028_p2p_kv_gossip --all-targets -- -D warnings
cargo test -p p028_p2p_kv_gossip
```

## Stretch Goals

- Wire GossipMessage to libp2p gossipsub.
