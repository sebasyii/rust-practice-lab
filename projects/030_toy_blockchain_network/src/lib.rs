use p029_toy_blockchain_core::{Block, Transaction};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NetworkMessage {
    Transaction(Transaction),
    Chain(Vec<Block>),
}

#[derive(Debug, Clone)]
pub struct NodeState {
    _chain: Vec<Block>,
    _mempool: Vec<Transaction>,
    _difficulty_prefix: String,
}

impl NodeState {
    pub fn new(_chain: Vec<Block>, _difficulty_prefix: impl Into<String>) -> Self {
        todo!("create node state")
    }

    pub fn receive(&mut self, _message: NetworkMessage) -> bool {
        todo!("apply one network message")
    }

    pub fn mempool(&self) -> &[Transaction] {
        todo!("return the mempool")
    }

    pub fn chain(&self) -> &[Block] {
        todo!("return the current chain")
    }
}
