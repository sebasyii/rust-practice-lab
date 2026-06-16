# Rubric

## Correctness

- The public API in `README.md` is implemented exactly.
- All tests in `tests/basic.rs` pass.
- Edge cases described in the rules are handled without panics.

## Rust Concepts

- Required constructs are visible in the implementation: TcpListener, TcpStream, tokio::select.
- Forbidden constructs are avoided: unsafe, unwrap.
- Ownership and borrowing choices fit the project level.

## Code Quality

- Code is formatted with rustfmt.
- Clippy passes with warnings denied.
- Names are clear and functions stay focused.

## Review Notes

A passing solution should be explainable by the learner in a few sentences and should not rely on behavior outside the README and tests.
