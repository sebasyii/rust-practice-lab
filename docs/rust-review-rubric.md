# Rust Review Rubric

Use this rubric together with each project's `rubric.md`.

## Correctness

- The public API matches the README exactly.
- Behavioral tests pass.
- Edge cases described in the README are handled.
- Recoverable failures return `Result` or `Option` instead of panicking.

## Compile and Tooling

- `cargo fmt --check` passes.
- `cargo clippy --all-targets -- -D warnings` passes for the target project.
- `cargo test -p ...` passes.

## Rust Idioms

- Ownership and borrowing are intentional.
- Data modeling uses structs, enums, traits, or generics appropriately for the project.
- Public APIs are predictable and do not expose unnecessary internals.
- Error types are specific enough for callers to act on.

## Readability

- Function names describe behavior.
- Control flow is simple enough for a learner to explain.
- Comments explain non-obvious decisions, not obvious syntax.

## Feedback

Lead with blocking issues, not style nits. Keep the final review short and action-oriented. Always include one next step.
