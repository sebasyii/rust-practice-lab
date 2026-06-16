# 018: Generic Cache

## Goal

Design a small generic cache around HashMap.

Concepts: `generics`, `HashMap`, `API design`

## What To Build

Implement a typed cache with insertion, lookup, and lazy population.

## Public API

Implement exactly this public API:

- `pub struct Cache<K, V>`
- `pub fn new() -> Cache<K, V>`
- `pub fn insert(&mut self, key: K, value: V) -> Option<V>`
- `pub fn get(&self, key: &K) -> Option<&V>`
- `pub fn get_or_insert_with(&mut self, key: K, build: impl FnOnce() -> V) -> &V`

## Input And Output Behavior

Follow the behavior asserted in `tests/basic.rs`. Return `Option` or `Result` for missing data and recoverable errors instead of panicking.

## Rules

- Constrain K with Eq + Hash only where required.
- Do not clone keys or values in get_or_insert_with.
- Expose len and is_empty.

Forbidden constructs: `unsafe`, `unwrap`

## Tests To Run

```bash
cargo fmt --check
cargo clippy -p p018_generic_cache --all-targets -- -D warnings
cargo test -p p018_generic_cache
```

## Stretch Goals

- Add remove and clear methods.
