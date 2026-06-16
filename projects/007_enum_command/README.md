# 007: Enum Command

## Goal

Model user commands with an enum and apply them with match.

Concepts: `enums`, `command modeling`, `match`, `state changes`

## What To Build

Parse simple todo commands and update an in-memory task list.

## Public API

Implement exactly this public API:

- `pub enum Command { Add(String), Remove(usize), Clear, List }`
- `pub fn parse_command(input: &str) -> Result<Command, String>`
- `pub fn apply_command(command: Command, tasks: &mut Vec<String>) -> Vec<String>`

## Input And Output Behavior

Follow the behavior asserted in `tests/basic.rs`. Return `Option` or `Result` for missing data and recoverable errors instead of panicking.

## Rules

- Use enum variants for command intent.
- Use one-based indexes for Remove.
- Return a snapshot of tasks after each command.

Forbidden constructs: `unsafe`, `unwrap`

## Tests To Run

```bash
cargo fmt --check
cargo clippy -p p007_enum_command --all-targets -- -D warnings
cargo test -p p007_enum_command
```

## Stretch Goals

- Add a Complete command with a richer task type.
