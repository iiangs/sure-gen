use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Block {
    pub index: u64,
    pub timestamp: DateTime<Utc>,
    pub data: BlockData,
    pub prev_hash: String,
    pub hash: String,
    pub nonce: u64,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub enum BlockData {
    PolicyCreated {
        policy_id: u64,
        prompt_hash: String,
        premium: u64,
    },
    InferenceCompleted {
        policy_id: u64,
        output_hash: String,
        quality_score: u8,
    },
    ClaimSubmitted {
        policy_id: u64,
        payout_amount: u64,
        reason: String,
    },
}

impl Block {
    pub fn new(index: u64, data: BlockData, prev_hash: String) -> Self {
        let mut block = Self {
            index,
            timestamp: Utc::now(),
            data,
            prev_hash,
            hash: String::new(),
            nonce: 0,
        };
        block.hash = block.calculate_hash();
        block
    }

    fn calculate_hash(&self) -> String {
        let mut hasher = Sha256::new();
        hasher.update(self.index.to_be_bytes());
        hasher.update(self.timestamp.to_rfc3339());
        hasher.update(serde_json::to_string(&self.data).unwrap());
        hasher.update(&self.prev_hash);
        hasher.update(self.nonce.to_be_bytes());
        format!("{:x}", hasher.finalize())
    }
}

pub struct Blockchain {
    pub chain: Vec<Block>,
}

impl Blockchain {
    pub fn new() -> Self {
        let genesis = Block::new(0, BlockData::PolicyCreated {
            policy_id: 0,
            prompt_hash: "GENESIS".into(),
            premium: 0,
        }, "0".into());
        
        Self { chain: vec![genesis] }
    }

    pub fn add_block(&mut self, data: BlockData) -> Block {
        let prev = self.chain.last().unwrap();
        let block = Block::new(prev.index + 1, data, prev.hash.clone());
        self.chain.push(block.clone());
        block
    }

    pub fn is_valid(&self) -> bool {
        for i in 1..self.chain.len() {
            let curr = &self.chain[i];
            let prev = &self.chain[i - 1];
            
            if curr.hash != curr.calculate_hash() {
                return false;
            }
            if curr.prev_hash != prev.hash {
                return false;
            }
        }
        true
    }

    pub fn get_policies(&self) -> Vec<(u64, String, u64)> {
        self.chain.iter()
            .filter_map(|b| match &b.data {
                BlockData::PolicyCreated { policy_id, prompt_hash, premium } => 
                    Some((*policy_id, prompt_hash.clone(), *premium)),
                _ => None,
            })
            .collect()
    }

    pub fn get_claims(&self) -> Vec<(u64, u64, String)> {
        self.chain.iter()
            .filter_map(|b| match &b.data {
                BlockData::ClaimSubmitted { policy_id, payout_amount, reason } => 
                    Some((*policy_id, *payout_amount, reason.clone())),
                _ => None,
            })
            .collect()
    }
}
