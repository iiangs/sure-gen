use sure_gen::{InsuranceEngine, ClaimResult, Prompt, Premium, Output};

fn main() {
    let mut engine = InsuranceEngine::new();
    
    // Case 1: Good output
    let prompt1 = Prompt {
        template: "Write a Python function".into(),
        parameters: serde_json::json!({}),
    };
    let policy1 = engine.purchase_policy(&prompt1, Premium(100));
    
    let good_output = Output {
        content: "def function()".into(),
        token_count: 100,
    };
    
    let result1 = engine.process_inference(policy1.id, &prompt1, &good_output);
    println!("Case 1 (Good): Querying quality score...");
    
    // Case 2: Bad output  
    let prompt2 = Prompt {
        template: "Translate to French".into(),
        parameters: serde_json::json!({}),
    };
    let policy2 = engine.purchase_policy(&prompt2, Premium(100));
    
    let bad_output = Output {
        content: "X".into(),
        token_count: 1,
    };
    
    println!("\nCase 2 (Bad output):");
    let result2 = engine.process_inference(policy2.id, &prompt2, &bad_output);
    
    if !result2 {
        match engine.claim(policy2.id, &prompt2, &bad_output) {
            ClaimResult::Approved(payout) => {
                println!("  ✓ CLAIM APPROVED");
                println!("  Payout: {} units", payout.amount);
                println!("  Reason: {}", payout.reason);
            }
            ClaimResult::Rejected(msg) => println!("  ✗ Rejected: {}", msg),
        }
    } else {
        println!("  Quality passed threshold");
    }
}
