use chrono::Utc;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::transaction::transaction::Transaction;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Block {
    pub index: u64,
    pub timestamp: u128,
    pub previous_hash: String,
    pub hash: String,
    pub nonce: u64,
    pub difficulty: u32,
    pub transactions: Vec<Transaction>, // tạm dùng String, sau sẽ thay bằng Transaction struct
    pub miner: String,
}

impl Block {
    pub fn new(
        index: u64,
        previous_hash: String,
        transactions: Vec<Transaction>,
        difficulty: u32,
        miner: String,
    ) -> Self {
        let timestamp = Utc::now().timestamp_millis() as u128;
        let mut block = Block {
            index,
            timestamp,
            previous_hash,
            hash: String::new(),
            nonce: 0,
            difficulty,
            transactions,
            miner,
        };

        block.mine_block();
        block
    }

    pub fn calculate_hash(&self) -> String {
        let mut hasher = Sha256::new();
        let input = format!(
            "{}{}{}{}{:?}{}",
            self.index,
            self.timestamp,
            self.previous_hash,
            self.nonce,
            self.transactions,
            self.miner
        );
        hasher.update(input.as_bytes());
        format!("{:x}", hasher.finalize())
    }

    pub fn mine_block(&mut self) {
        let target_prefix = "0".repeat(self.difficulty as usize);

        loop {
            self.hash = self.calculate_hash();
            if self.hash.starts_with(&target_prefix) {
                break;
            }
            self.nonce += 1;
        }

        println!("⛏️  Mined block {} with hash {}", self.index, self.hash);
    }
}
