use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Clone, Serialize, Deserialize)]
pub struct PromptHash(pub [u8; 32]);

#[derive(Clone, Serialize, Deserialize)]
pub struct OutputHash(pub [u8; 32]);

#[derive(Clone, Serialize, Deserialize)]
pub struct Premium(pub u64);

#[derive(Clone, Serialize, Deserialize)]
pub struct QualityScore(pub u8);

impl QualityScore {
    pub fn threshold() -> Self {
        QualityScore(75)
    }
    
    pub fn meets_threshold(&self, threshold: &QualityScore) -> bool {
        self.0 >= threshold.0
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Prompt {
    pub template: String,
    pub parameters: serde_json::Value,
}

impl Prompt {
    pub fn hash(&self) -> PromptHash {
        let mut hasher = Sha256::new();
        hasher.update(&self.template);
        hasher.update(serde_json::to_string(&self.parameters).unwrap());
        PromptHash(hasher.finalize().into())
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Output {
    pub content: String,
    pub token_count: u32,
}

impl Output {
    pub fn hash(&self) -> OutputHash {
        let mut hasher = Sha256::new();
        hasher.update(&self.content);
        OutputHash(hasher.finalize().into())
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Policy {
    pub id: u64,
    pub prompt_hash: PromptHash,
    pub premium: Premium,
    pub status: PolicyStatus,
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub enum PolicyStatus {
    Active,
    Validated,
    Claimed,
    Expired,
}
