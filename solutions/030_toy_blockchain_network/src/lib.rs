use p029_toy_blockchain_core::{validate_chain, Block, Transaction};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NetworkMessage {
    Transaction(Transaction),
    Chain(Vec<Block>),
}

#[derive(Debug, Clone)]
pub struct NodeState {
    chain: Vec<Block>,
    mempool: Vec<Transaction>,
    difficulty_prefix: String,
}

impl NodeState {
    pub fn new(chain: Vec<Block>, difficulty_prefix: impl Into<String>) -> Self {
        Self {
            chain,
            mempool: Vec::new(),
            difficulty_prefix: difficulty_prefix.into(),
        }
    }

    pub fn receive(&mut self, message: NetworkMessage) -> bool {
        match message {
            NetworkMessage::Transaction(transaction) => {
                if self.mempool.contains(&transaction) {
                    return false;
                }
                self.mempool.push(transaction);
                true
            }
            NetworkMessage::Chain(chain) => {
                if chain.len() <= self.chain.len() {
                    return false;
                }
                if !validate_chain(&chain, &self.difficulty_prefix) {
                    return false;
                }
                self.chain = chain;
                self.mempool.clear();
                true
            }
        }
    }

    pub fn mempool(&self) -> &[Transaction] {
        &self.mempool
    }

    pub fn chain(&self) -> &[Block] {
        &self.chain
    }
}
