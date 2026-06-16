# Research Basis

This curriculum follows official Rust and ecosystem references where possible.

## Rust Language

- The Rust Book: ownership and borrowing, structs, enums, match, Option, Result, error handling, and testing. Source: https://doc.rust-lang.org/book/
- The Cargo Book: packages, crates, workspaces, and `cargo test`. Source: https://doc.rust-lang.org/cargo/
- Rustfmt: formatting as a shared standard. Source: https://github.com/rust-lang/rustfmt
- Clippy: correctness, suspicious code, style, complexity, and performance lints. Source: https://doc.rust-lang.org/clippy/
- Rust API Guidelines: naming, constructors, type safety, validation, and error types. Source: https://rust-lang.github.io/api-guidelines/
- Rustlings: inspiration for small focused exercises and fast feedback loops. Source: https://github.com/rust-lang/rustlings

## Async and Networking

- Tokio docs: async runtime, tasks, channels, TCP, timers, and graceful shutdown patterns. Source: https://tokio.rs/
- libp2p Rust docs and examples: peer identity, Swarm, discovery, request/response, and gossip-style protocols. Source: https://github.com/libp2p/rust-libp2p

## Teaching Approach

The tutor behavior uses formative feedback: show what works, identify the next blocker, and give one concrete next step. Projects are intentionally small at first, then combine concepts for retrieval practice. Hints should progress from conceptual nudges to API reminders to small code excerpts only when needed. Full solutions should be withheld until explicitly requested.
