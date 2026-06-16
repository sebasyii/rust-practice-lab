use sha2::{Digest, Sha256};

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
    index: u64,
    previous_hash: &str,
    nonce: u64,
    transactions: &[Transaction],
) -> String {
    let mut hasher = Sha256::new();
    hasher.update(index.to_le_bytes());
    hasher.update(previous_hash.as_bytes());
    hasher.update(nonce.to_le_bytes());
    for transaction in transactions {
        hasher.update(transaction.from.as_bytes());
        hasher.update(transaction.to.as_bytes());
        hasher.update(transaction.amount.to_le_bytes());
    }

    let digest = hasher.finalize();
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn genesis_block() -> Block {
    let transactions = Vec::new();
    let hash = calculate_hash(0, "genesis", 0, &transactions);
    Block {
        index: 0,
        previous_hash: "genesis".to_string(),
        nonce: 0,
        transactions,
        hash,
    }
}

pub fn mine_block(
    previous: &Block,
    transactions: Vec<Transaction>,
    difficulty_prefix: &str,
) -> Block {
    let index = previous.index + 1;
    let previous_hash = previous.hash.clone();
    let mut nonce = 0;

    loop {
        let hash = calculate_hash(index, &previous_hash, nonce, &transactions);
        if hash.starts_with(difficulty_prefix) {
            return Block {
                index,
                previous_hash,
                nonce,
                transactions,
                hash,
            };
        }
        nonce += 1;
    }
}

pub fn validate_chain(chain: &[Block], difficulty_prefix: &str) -> bool {
    let Some(first) = chain.first() else {
        return false;
    };
    if first.index != 0 || first.previous_hash != "genesis" {
        return false;
    }

    for (index, block) in chain.iter().enumerate() {
        let expected_hash = calculate_hash(
            block.index,
            &block.previous_hash,
            block.nonce,
            &block.transactions,
        );
        if block.hash != expected_hash {
            return false;
        }
        if index > 0 && !block.hash.starts_with(difficulty_prefix) {
            return false;
        }
        if index > 0 {
            let previous = &chain[index - 1];
            if block.index != previous.index + 1 || block.previous_hash != previous.hash {
                return false;
            }
        }
    }

    true
}
