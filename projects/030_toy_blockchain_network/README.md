# 030: Toy Blockchain Network

## Goal

Simulate network messages for the educational toy blockchain.

Concepts: `P2P sync`, `mempool gossip`, `toy consensus simulation`

## What To Build

Apply transaction gossip and longer valid chain announcements to node state.

## Public API

Implement exactly this public API:

- `pub enum NetworkMessage { Transaction(Transaction), Chain(Vec<Block>) }`
- `pub struct NodeState`
- `pub fn NodeState::receive(&mut self, message: NetworkMessage) -> bool`
- `pub fn NodeState::mempool(&self) -> &[Transaction]`
- `pub fn NodeState::chain(&self) -> &[Block]`

## Input And Output Behavior

Follow the behavior asserted in `tests/basic.rs`. Return `Option` or `Result` for missing data and recoverable errors instead of panicking.

## Rules

- This is an educational toy system, not production blockchain networking.
- Accept a remote chain only when it is longer and validate_chain returns true.
- Deduplicate transactions in the mempool.

Forbidden constructs: `unsafe`, `unwrap`

## Tests To Run

```bash
cargo fmt --check
cargo clippy -p p030_toy_blockchain_network --all-targets -- -D warnings
cargo test -p p030_toy_blockchain_network
```

## Stretch Goals

- Add libp2p request/response sync around NetworkMessage.
