#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction {
    pub from: String,
    pub to: String,
    pub amount: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub index: u64,
    pub previous_hash: String,
    pub nonce: u64,
    pub transactions: Vec<Transaction>,
    pub hash: String,
}

pub fn calculate_hash(
    _index: u64,
    _previous_hash: &str,
    _nonce: u64,
    _transactions: &[Transaction],
) -> String {
    todo!("hash the block fields")
}

pub fn genesis_block() -> Block {
    todo!("construct the genesis block")
}

pub fn mine_block(
    _previous: &Block,
    _transactions: Vec<Transaction>,
    _difficulty_prefix: &str,
) -> Block {
    todo!("mine the next toy block")
}

pub fn validate_chain(_chain: &[Block], _difficulty_prefix: &str) -> bool {
    todo!("validate hashes, links, indexes, and difficulty")
}
