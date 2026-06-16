# 029: Toy Blockchain Core

## Goal

Implement the core data validation for an educational toy blockchain.

Concepts: `blocks`, `hashes`, `transactions`, `validation`, `chain selection`

## What To Build

Create blocks, hash them, mine with a small prefix target, and validate chains.

## Public API

Implement exactly this public API:

- `pub struct Transaction { pub from: String, pub to: String, pub amount: u64 }`
- `pub struct Block { pub index: u64, pub previous_hash: String, pub nonce: u64, pub transactions: Vec<Transaction>, pub hash: String }`
- `pub fn genesis_block() -> Block`
- `pub fn mine_block(previous: &Block, transactions: Vec<Transaction>, difficulty_prefix: &str) -> Block`
- `pub fn validate_chain(chain: &[Block], difficulty_prefix: &str) -> bool`

## Input And Output Behavior

Follow the behavior asserted in `tests/basic.rs`. Return `Option` or `Result` for missing data and recoverable errors instead of panicking.

## Rules

- State clearly that this is not production consensus.
- Recompute hashes during validation.
- Reject broken previous_hash links.

Forbidden constructs: `unsafe`, `unwrap`

## Tests To Run

```bash
cargo fmt --check
cargo clippy -p p029_toy_blockchain_core --all-targets -- -D warnings
cargo test -p p029_toy_blockchain_core
```

## Stretch Goals

- Add transaction signatures as a separate exercise, not as real security.
