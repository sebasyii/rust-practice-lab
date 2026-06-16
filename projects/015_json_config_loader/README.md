# 015: JSON Config Loader

## Goal

Load JSON configuration and validate it at the boundary.

Concepts: `serde`, `serde_json`, `validation`, `configuration`

## What To Build

Deserialize an app config from JSON, then reject invalid names and ports.

## Public API

Implement exactly this public API:

- `pub struct AppConfig { pub app_name: String, pub port: u16, pub debug: bool }`
- `pub enum ConfigError { Json(serde_json::Error), EmptyName, InvalidPort }`
- `pub fn load_config_str(input: &str) -> Result<AppConfig, ConfigError>`

## Input And Output Behavior

Follow the behavior asserted in `tests/basic.rs`. Return `Option` or `Result` for missing data and recoverable errors instead of panicking.

## Rules

- Use serde_json for parsing.
- Reject empty app_name after trimming.
- Reject port 0.

Forbidden constructs: `unsafe`, `unwrap`, `panic`

## Tests To Run

```bash
cargo fmt --check
cargo clippy -p p015_json_config_loader --all-targets -- -D warnings
cargo test -p p015_json_config_loader
```

## Stretch Goals

- Add load_config_file using std::fs.
