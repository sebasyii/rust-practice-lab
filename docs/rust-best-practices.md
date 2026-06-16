# Rust Best Practices

## Beginner Rules

- Prefer clear code over clever code.
- Avoid `unwrap` unless a project explicitly allows it.
- Avoid unnecessary `clone`; borrow when ownership is not required.
- Use `match` when the project is teaching `match`.
- Use `Result` for recoverable errors.
- Keep functions small and named clearly.
- Write behavior-focused tests.

## Intermediate Rules

- Model states with enums when the set of states is known.
- Prefer meaningful types over bool flags when the API would otherwise be ambiguous.
- Validate inputs at boundaries.
- Design public APIs predictably: clear constructors, accessors, and error types.
- Use custom error types for library boundaries.
- Document public APIs, especially library crates.
- Avoid async task leaks.
- Handle shutdown explicitly in async services.

## Tooling Rules

Run the commands listed in each project's `metadata.toml`. The common baseline is:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

For individual projects, prefer:

```bash
cargo clippy -p pNNN_project_name --all-targets -- -D warnings
cargo test -p pNNN_project_name
```
