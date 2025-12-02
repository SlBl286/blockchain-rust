use crate::{blockchain::block::Block, transaction::transaction::Transaction};

#[derive(Debug)]
pub struct Blockchain {
    pub chain: Vec<Block>,
    pub difficulty: u32,
}

impl Blockchain {
    pub fn new() -> Self {
        let genesis_block = Block::new(
            0,
            String::from("0"),
            vec![],
            2,
            "genesis".into(),
        );

        Blockchain {
            chain: vec![genesis_block],
            difficulty: 2,
        }
    }

    pub fn add_block(&mut self, transactions: Vec<Transaction>, miner: String) {
        let last_hash = self.chain.last().unwrap().hash.clone();
        let index = self.chain.len() as u64;

        let block = Block::new(
            index,
            last_hash,
            transactions,
            self.difficulty,
            miner,
        );

        self.chain.push(block);
    }

    pub fn is_valid(&self) -> bool {
        for i in 1..self.chain.len() {
            let current = &self.chain[i];
            let previous = &self.chain[i - 1];

            if current.hash != current.calculate_hash() {
                return false;
            }
            if current.previous_hash != previous.hash {
                return false;
            }
        }
        true
    }
}
