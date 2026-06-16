use p027_libp2p_ping_discovery::{generate_local_peer, peer_id_string};

#[test]
fn generates_distinct_peer_ids() {
    let first = generate_local_peer();
    let second = generate_local_peer();

    assert_ne!(first.peer_id, second.peer_id);
    assert!(!peer_id_string(&first).is_empty());
}
