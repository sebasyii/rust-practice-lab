# 011: CLI Calculator

## Goal

Build a tiny calculator with a reusable parser and CLI entry point.

Concepts: `command-line args`, `parsing`, `errors`

## What To Build

Parse three CLI tokens, calculate the result, and report errors cleanly.

## Public API

Implement exactly this public API:

- `pub enum Operator { Add, Subtract, Multiply, Divide }`
- `pub enum CalculatorError { WrongArgCount, BadNumber, BadOperator, DivideByZero }`
- `pub fn parse_expression(args: &[&str]) -> Result<(i64, Operator, i64), CalculatorError>`
- `pub fn calculate(left: i64, operator: Operator, right: i64) -> Result<i64, CalculatorError>`

## Input And Output Behavior

Follow the behavior asserted in `tests/basic.rs`. Return `Option` or `Result` for missing data and recoverable errors instead of panicking.

## Rules

- Do not panic for invalid input.
- Division by zero must return an error.
- Keep parsing in the library so tests do not need to spawn the binary.

Forbidden constructs: `unsafe`, `unwrap`, `panic`

## Tests To Run

```bash
cargo fmt --check
cargo clippy -p p011_cli_calculator --all-targets -- -D warnings
cargo test -p p011_cli_calculator
```

## Stretch Goals

- Add modulo support.
