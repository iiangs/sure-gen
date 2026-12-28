use crate::models::*;

pub struct InsuranceContract {
    policies: std::collections::HashMap<u64, Policy>,
    next_id: u64,
}

impl InsuranceContract {
    pub fn new() -> Self {
        Self {
            policies: std::collections::HashMap::new(),
            next_id: 1,
        }
    }
    
    pub fn underwrite(&mut self, prompt: &Prompt, premium: Premium) -> Policy {
        let policy = Policy {
            id: self.next_id,
            prompt_hash: prompt.hash(),
            premium,
            status: PolicyStatus::Active,
        };
        self.next_id += 1;
        self.policies.insert(policy.id, policy.clone());
        policy
    }
    
    pub fn update_status(&mut self, policy_id: u64, status: PolicyStatus) {
        if let Some(policy) = self.policies.get_mut(&policy_id) {
            policy.status = status;
        }
    }
    
    pub fn get_policy(&self, policy_id: u64) -> Option<&Policy> {
        self.policies.get(&policy_id)
    }
}
