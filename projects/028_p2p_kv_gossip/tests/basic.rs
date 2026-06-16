use p028_p2p_kv_gossip::{GossipMessage, KvStore};

fn message(value: &str, version: u64) -> GossipMessage {
    GossipMessage {
        key: "color".to_string(),
        value: value.to_string(),
        version,
        origin_peer: "peer-a".to_string(),
    }
}

#[test]
fn applies_newer_messages_only() {
    let mut store = KvStore::new();

    assert!(store.apply(message("blue", 1)));
    assert!(!store.apply(message("red", 1)));
    assert!(!store.apply(message("green", 0)));
    assert!(store.apply(message("purple", 2)));

    let value = store.get("color").expect("value exists");
    assert_eq!(value.value, "purple");
    assert_eq!(value.version, 2);
}
