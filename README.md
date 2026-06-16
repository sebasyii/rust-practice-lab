# Rust Practice Lab

A Cargo workspace with 30 progressively harder Rust projects. The lab starts with syntax and ownership fundamentals, moves through useful CLI and library tools, then introduces async Rust, libp2p concepts, and an educational toy blockchain.

The starter crates in `projects/` are intentionally small and testable. They contain public API stubs, not completed solutions. Reference implementations live separately in `solutions/` and should be used after attempting a project or when explicitly asking an LLM tutor for a full solution.

## Quick Start

```bash
cargo xtask list
open projects/001_variables_and_functions/README.md
```

Edit the starter code in:

```text
projects/001_variables_and_functions/src/lib.rs
```

Then run the project checks:

```bash
cargo xtask check-project 001
```

`check-project` runs formatting, Clippy, and the project tests. It is expected to fail until you implement that project.

Starter repository integrity checks:

```bash
cargo fmt --check
cargo check --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --no-run
cargo xtask validate-structure
```

After all projects have been implemented, `cargo xtask check-all` runs the full workspace test suite.

Local learner progress can be kept in `.learner/progress.toml`; that directory is ignored by git.

## Curriculum

| ID | Project | Phase | Level |
| --- | --- | --- | --- |
| 001 | [Variables and Functions](projects/001_variables_and_functions/README.md) | core-rust | beginner |
| 002 | [If and Match](projects/002_if_and_match/README.md) | core-rust | beginner |
| 003 | [FizzBuzz with Match](projects/003_fizzbuzz_match/README.md) | core-rust | beginner |
| 004 | [String Lengths](projects/004_string_lengths/README.md) | core-rust | beginner |
| 005 | [Option Basics](projects/005_option_basics/README.md) | core-rust | beginner |
| 006 | [Result Parser](projects/006_result_parser/README.md) | core-rust | beginner |
| 007 | [Enum Command](projects/007_enum_command/README.md) | core-rust | beginner |
| 008 | [Struct Methods](projects/008_struct_methods/README.md) | core-rust | beginner |
| 009 | [Vec Filtering](projects/009_vec_filtering/README.md) | small-tools | beginner |
| 010 | [HashMap Inventory](projects/010_hashmap_inventory/README.md) | small-tools | beginner |
| 011 | [CLI Calculator](projects/011_cli_calculator/README.md) | small-tools | beginner |
| 012 | [Todo List File](projects/012_todo_list_file/README.md) | small-tools | beginner |
| 013 | [Mini Grep](projects/013_mini_grep/README.md) | small-tools | beginner |
| 014 | [CSV Summary](projects/014_csv_summary/README.md) | small-tools | intermediate |
| 015 | [JSON Config Loader](projects/015_json_config_loader/README.md) | small-tools | intermediate |
| 016 | [Iterator Report](projects/016_iterator_report/README.md) | idiomatic-rust | intermediate |
| 017 | [Trait Formatter](projects/017_trait_formatter/README.md) | idiomatic-rust | intermediate |
| 018 | [Generic Cache](projects/018_generic_cache/README.md) | idiomatic-rust | intermediate |
| 019 | [Error Types](projects/019_error_types/README.md) | idiomatic-rust | intermediate |
| 020 | [Library Crate](projects/020_library_crate/README.md) | idiomatic-rust | intermediate |
| 021 | [HTTP Status Checker](projects/021_http_status_checker/README.md) | idiomatic-rust | intermediate |
| 022 | [Async Basics](projects/022_async_basics/README.md) | async-rust | intermediate |
| 023 | [Tokio Tasks and Channels](projects/023_tokio_tasks_channels/README.md) | async-rust | intermediate |
| 024 | [TCP Echo Server](projects/024_tcp_echo_server/README.md) | async-rust | intermediate |
| 025 | [Async Chat Server](projects/025_async_chat_server/README.md) | async-rust | intermediate |
| 026 | [Graceful Shutdown](projects/026_graceful_shutdown/README.md) | async-rust | intermediate |
| 027 | [libp2p Ping Discovery](projects/027_libp2p_ping_discovery/README.md) | p2p-blockchain | advanced |
| 028 | [P2P KV Gossip](projects/028_p2p_kv_gossip/README.md) | p2p-blockchain | advanced |
| 029 | [Toy Blockchain Core](projects/029_toy_blockchain_core/README.md) | p2p-blockchain | advanced |
| 030 | [Toy Blockchain Network](projects/030_toy_blockchain_network/README.md) | p2p-blockchain | advanced |

## Tutor Workflow

The root `AGENTS.md` defines tutor modes such as `explain project N`, `hint project N`, `check my N work`, `show solution project N`, and `next project`. It instructs the agent to consult the shared Rust best-practice docs and each project's rubric before reviewing work.
