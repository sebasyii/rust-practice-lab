# 021: HTTP Status Checker

## Goal

Classify HTTP responses and expose a simple checker CLI.

Concepts: `reqwest`, `external errors`, `clean CLI output`

## What To Build

Fetch a URL status code and classify it as success, redirect, client error, etc.

## Public API

Implement exactly this public API:

- `pub enum StatusClass { Informational, Success, Redirection, ClientError, ServerError, Unknown }`
- `pub fn classify_status(status: reqwest::StatusCode) -> StatusClass`
- `pub fn fetch_status(url: &str) -> Result<reqwest::StatusCode, reqwest::Error>`

## Input And Output Behavior

Follow the behavior asserted in `tests/basic.rs`. Return `Option` or `Result` for missing data and recoverable errors instead of panicking.

## Rules

- Do not perform network access in unit tests.
- Let reqwest errors propagate.
- Keep CLI output concise.

Forbidden constructs: `unsafe`, `unwrap`, `panic`

## Tests To Run

```bash
cargo fmt --check
cargo clippy -p p021_http_status_checker --all-targets -- -D warnings
cargo test -p p021_http_status_checker
```

## Stretch Goals

- Add timeout configuration.
