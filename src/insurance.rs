use crate::models::*;
use crate::blockchain::{Blockchain, BlockData};
use crate::validator::Validator;

pub struct InsuranceEngine {
    contract: crate::contract::InsuranceContract,
    pub blockchain: Blockchain,
}

#[derive(Debug, serde::Serialize)]
pub enum ClaimResult {
    Approved(Payout),
    Rejected(String),
}

#[derive(Debug, serde::Serialize)]
pub struct Payout {
    pub amount: u64,
    pub reason: String,
}

impl InsuranceEngine {
    pub fn new() -> Self {
        Self {
            contract: crate::contract::InsuranceContract::new(),
            blockchain: Blockchain::new(),
        }
    }
    
    pub fn purchase_policy(&mut self, prompt: &Prompt, premium: Premium) -> Policy {
        let policy = self.contract.underwrite(prompt, premium);
        
        // 上链
        self.blockchain.add_block(BlockData::PolicyCreated {
            policy_id: policy.id,
            prompt_hash: hex::encode(&policy.prompt_hash.0[..8]),
            premium: policy.premium.0,
        });
        
        policy
    }
    
    pub fn process_inference(&mut self, policy_id: u64, prompt: &Prompt, output: &Output) -> bool {
        if let Some(policy) = self.contract.get_policy(policy_id) {
            if policy.prompt_hash.0 == prompt.hash().0 {
                let is_valid = Validator::validate(policy, prompt, output);
                
                // 上链
                let quality = Validator::assess_quality(prompt, output);
                self.blockchain.add_block(BlockData::InferenceCompleted {
                    policy_id,
                    output_hash: hex::encode(&output.hash().0[..8]),
                    quality_score: quality.0,
                });
                
                if is_valid {
                    self.contract.update_status(policy_id, PolicyStatus::Validated);
                }
                return is_valid;
            }
        }
        false
    }
    
    pub fn claim(&mut self, policy_id: u64, prompt: &Prompt, output: &Output) -> ClaimResult {
        let policy = match self.contract.get_policy(policy_id) {
            Some(p) => p.clone(),
            None => return ClaimResult::Rejected("Policy not found".into()),
        };
        
        if policy.status != PolicyStatus::Active {
            return ClaimResult::Rejected("Policy not active".into());
        }
        
        let quality = Validator::assess_quality(prompt, output);
        
        if !quality.meets_threshold(&QualityScore::threshold()) {
            self.contract.update_status(policy_id, PolicyStatus::Claimed);
            
            let payout = Payout {
                amount: policy.premium.0,
                reason: format!("Quality score {} below threshold", quality.0),
            };
            
            // 上链
            self.blockchain.add_block(BlockData::ClaimSubmitted {
                policy_id,
                payout_amount: payout.amount,
                reason: payout.reason.clone(),
            });
            
            return ClaimResult::Approved(payout);
        }
        
        ClaimResult::Rejected("Quality meets threshold".into())
    }
}
