# Hints

Use these progressively. Do not jump to a later hint until you have tried the earlier one.

## Hint 1

libp2p::identity::Keypair::generate_ed25519 creates a local keypair.

## Hint 2

PeerId::from(keypair.public()) derives the stable peer ID.

## Hint 3

Peer IDs stringify cleanly for logs and config files.
