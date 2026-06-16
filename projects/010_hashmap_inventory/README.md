# 010: HashMap Inventory

## Goal

Count and update inventory values with HashMap.

Concepts: `HashMap`, `counting`, `ownership in collections`

## What To Build

Implement item counting and stock update helpers.

## Public API

Implement exactly this public API:

- `pub fn count_items<I, S>(items: I) -> HashMap<String, u32>`
- `pub fn add_stock(inventory: &mut HashMap<String, u32>, item: impl Into<String>, amount: u32)`
- `pub fn most_stocked(inventory: &HashMap<String, u32>) -> Option<(String, u32)>`

## Input And Output Behavior

Follow the behavior asserted in `tests/basic.rs`. Return `Option` or `Result` for missing data and recoverable errors instead of panicking.

## Rules

- Use the entry API for updates.
- Own keys inside the HashMap.
- Return None for an empty inventory.

Forbidden constructs: `unsafe`, `unwrap`

## Tests To Run

```bash
cargo fmt --check
cargo clippy -p p010_hashmap_inventory --all-targets -- -D warnings
cargo test -p p010_hashmap_inventory
```

## Stretch Goals

- Add remove_stock with an insufficient-stock error.
