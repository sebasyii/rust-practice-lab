use p029_toy_blockchain_core::{genesis_block, mine_block, validate_chain, Transaction};

#[test]
fn mines_and_validates_chain() {
    let genesis = genesis_block();
    let transaction = Transaction {
        from: "alice".to_string(),
        to: "bob".to_string(),
        amount: 10,
    };
    let block = mine_block(&genesis, vec![transaction], "0");
    let chain = vec![genesis, block];

    assert!(validate_chain(&chain, "0"));
}

#[test]
fn rejects_tampered_chain() {
    let genesis = genesis_block();
    let mut block = mine_block(&genesis, Vec::new(), "");
    block.previous_hash = "broken".to_string();
    assert!(!validate_chain(&[genesis, block], ""));
}
