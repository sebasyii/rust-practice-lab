# 006: Result Parser

## Goal

Parse text into a port number with useful recoverable errors.

Concepts: `Result`, `parsing`, `recoverable errors`, `Display`

## What To Build

Implement a parser that distinguishes empty, nonnumeric, and out-of-range input.

## Public API

Implement exactly this public API:

- `pub enum ParsePortError { Empty, NotNumber, OutOfRange }`
- `pub fn parse_port(input: &str) -> Result<u16, ParsePortError>`

## Input And Output Behavior

Follow the behavior asserted in `tests/basic.rs`. Return `Option` or `Result` for missing data and recoverable errors instead of panicking.

## Rules

- Trim whitespace before parsing.
- Return Result instead of panicking.
- Implement Display and Error for the error type.

Forbidden constructs: `unsafe`, `unwrap`, `panic`

## Tests To Run

```bash
cargo fmt --check
cargo clippy -p p006_result_parser --all-targets -- -D warnings
cargo test -p p006_result_parser
```

## Stretch Goals

- Add a parse_host_port function for strings like localhost:8080.
