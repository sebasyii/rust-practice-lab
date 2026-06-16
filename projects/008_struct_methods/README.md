# 008: Struct Methods

## Goal

Use a struct and methods to preserve a simple account invariant.

Concepts: `structs`, `methods`, `constructors`, `invariants`

## What To Build

Implement a BankAccount that never allows a negative balance.

## Public API

Implement exactly this public API:

- `pub struct BankAccount`
- `pub fn new(owner: impl Into<String>) -> BankAccount`
- `pub fn owner(&self) -> &str`
- `pub fn balance(&self) -> u64`
- `pub fn deposit(&mut self, cents: u64)`
- `pub fn withdraw(&mut self, cents: u64) -> bool`

## Input And Output Behavior

Follow the behavior asserted in `tests/basic.rs`. Return `Option` or `Result` for missing data and recoverable errors instead of panicking.

## Rules

- Keep fields private.
- Return false for overdrafts instead of panicking.
- Expose read-only accessors for owner and balance.

Forbidden constructs: `unsafe`, `unwrap`

## Tests To Run

```bash
cargo fmt --check
cargo clippy -p p008_struct_methods --all-targets -- -D warnings
cargo test -p p008_struct_methods
```

## Stretch Goals

- Add a transfer_to method between two accounts.
