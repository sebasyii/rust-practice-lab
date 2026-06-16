# 012: Todo List File

## Goal

Persist a small todo list to a text file.

Concepts: `file read/write`, `persistence`, `io::Result`

## What To Build

Load, save, add, and complete todo tasks using a simple line format.

## Public API

Implement exactly this public API:

- `pub struct Task { pub title: String, pub completed: bool }`
- `pub fn load_tasks(path: impl AsRef<Path>) -> io::Result<Vec<Task>>`
- `pub fn save_tasks(path: impl AsRef<Path>, tasks: &[Task]) -> io::Result<()>`
- `pub fn add_task(tasks: &mut Vec<Task>, title: impl Into<String>)`
- `pub fn complete_task(tasks: &mut [Task], index: usize) -> bool`

## Input And Output Behavior

Follow the behavior asserted in `tests/basic.rs`. Return `Option` or `Result` for missing data and recoverable errors instead of panicking.

## Rules

- Use a recoverable io::Result for file operations.
- Use one-based indexes for complete_task.
- Use a stable tab-separated file format: completed flag, tab, title.

Forbidden constructs: `unsafe`, `unwrap`, `panic`

## Tests To Run

```bash
cargo fmt --check
cargo clippy -p p012_todo_list_file --all-targets -- -D warnings
cargo test -p p012_todo_list_file
```

## Stretch Goals

- Add delete and list CLI commands.
