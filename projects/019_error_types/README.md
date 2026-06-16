# 019: Error Types

## Goal

Use a custom error type at a library boundary.

Concepts: `thiserror`, `custom errors`, `propagation`

## What To Build

Validate user registration input and return precise errors.

## Public API

Implement exactly this public API:

- `pub struct User { pub email: String, pub age: u8 }`
- `pub enum RegistrationError { EmptyEmail, InvalidEmail, Underage }`
- `pub fn register_user(email: impl Into<String>, age: u8) -> Result<User, RegistrationError>`

## Input And Output Behavior

Follow the behavior asserted in `tests/basic.rs`. Return `Option` or `Result` for missing data and recoverable errors instead of panicking.

## Rules

- Use thiserror::Error for the error enum.
- Return specific validation failures.
- Trim email input before validation.

Forbidden constructs: `unsafe`, `unwrap`, `panic`

## Tests To Run

```bash
cargo fmt --check
cargo clippy -p p019_error_types --all-targets -- -D warnings
cargo test -p p019_error_types
```

## Stretch Goals

- Add a PasswordTooShort error.
