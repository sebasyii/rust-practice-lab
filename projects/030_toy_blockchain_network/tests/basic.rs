use p029_toy_blockchain_core::{genesis_block, mine_block, Transaction};
use p030_toy_blockchain_network::{NetworkMessage, NodeState};

fn transaction() -> Transaction {
    Transaction {
        from: "alice".to_string(),
        to: "bob".to_string(),
        amount: 3,
    }
}

#[test]
fn deduplicates_transaction_gossip() {
    let mut node = NodeState::new(vec![genesis_block()], "");
    assert!(node.receive(NetworkMessage::Transaction(transaction())));
    assert!(!node.receive(NetworkMessage::Transaction(transaction())));
    assert_eq!(node.mempool().len(), 1);
}

#[test]
fn accepts_longer_valid_chain() {
    let genesis = genesis_block();
    let block = mine_block(&genesis, vec![transaction()], "");
    let longer_chain = vec![genesis.clone(), block];
    let mut node = NodeState::new(vec![genesis], "");

    assert!(node.receive(NetworkMessage::Chain(longer_chain)));
    assert_eq!(node.chain().len(), 2);
    assert!(node.mempool().is_empty());
}
