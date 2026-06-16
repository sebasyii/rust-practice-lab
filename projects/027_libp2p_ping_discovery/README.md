# 027: libp2p Ping Discovery

## Goal

Create local peer identities as the first step toward libp2p networking.

Concepts: `libp2p`, `peer identity`, `swarm basics`, `discovery`

## What To Build

Generate libp2p peer IDs and expose simple peer info.

## Public API

Implement exactly this public API:

- `pub struct LocalPeer { pub peer_id: PeerId }`
- `pub fn generate_local_peer() -> LocalPeer`
- `pub fn peer_id_string(peer: &LocalPeer) -> String`

## Input And Output Behavior

Follow the behavior asserted in `tests/basic.rs`. Return `Option` or `Result` for missing data and recoverable errors instead of panicking.

## Rules

- Use libp2p identity APIs for PeerId creation.
- Do not hardcode peer IDs.
- Keep the project focused on identity before adding full swarm behavior.

Forbidden constructs: `unsafe`, `unwrap`

## Tests To Run

```bash
cargo fmt --check
cargo clippy -p p027_libp2p_ping_discovery --all-targets -- -D warnings
cargo test -p p027_libp2p_ping_discovery
```

## Stretch Goals

- Add ping behaviour in a Swarm and print discovered peers.
