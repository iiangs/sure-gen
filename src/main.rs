use sure_gen::{InsuranceEngine, Prompt, Premium, Output};

fn main() {
    println!("AI Prompt Insurance Protocol Demo\n");
    println!("==================================\n");
    
    let mut engine = InsuranceEngine::new();
    
    // User creates a prompt
    let prompt = Prompt {
        template: "Write a detailed explanation of quantum computing".into(),
        parameters: serde_json::json!({"max_tokens": 500}),
    };
    
    // Purchase insurance before inference
    let premium = Premium(1000);
    let policy = engine.purchase_policy(&prompt, premium.clone());
    
    println!("Policy issued: #{}", policy.id);
    println!("Prompt hash: {:?}\n", &policy.prompt_hash.0[..8]);
    
    // Simulate AI inference
    let good_output = Output {
        content: "Quantum computing harnesses quantum mechanics principles...".into(),
        token_count: 150,
    };
    
    println!("Case 1: Valid output");
    let is_valid = engine.process_inference(policy.id, &prompt, &good_output);
    println!("Validation result: {}\n", if is_valid { "APPROVED" } else { "CLAIMABLE" });
    
    // Test with poor output
    let poor_output = Output {
        content: "Error: timeout".into(),
        token_count: 2,
    };
    
    let prompt2 = Prompt {
        template: "Explain machine learning algorithms".into(),
        parameters: serde_json::json!({"max_tokens": 300}),
    };
    
    let policy2 = engine.purchase_policy(&prompt2, Premium(800));
    println!("Case 2: Poor output");
    let is_valid = engine.process_inference(policy2.id, &prompt2, &poor_output);
    println!("Validation result: {}", if is_valid { "APPROVED" } else { "CLAIMABLE" });
}
