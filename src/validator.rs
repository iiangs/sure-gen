use crate::models::*;

pub struct Validator;

impl Validator {
    pub fn assess_quality(prompt: &Prompt, output: &Output) -> QualityScore {
        let mut score = 50u8;
        
        // Relevance check
        let prompt_keywords: Vec<&str> = prompt.template
            .split_whitespace()
            .filter(|w| w.len() > 3)
            .collect();
        
        let relevant_count = prompt_keywords
            .iter()
            .filter(|kw| output.content.to_lowercase().contains(&kw.to_lowercase()))
            .count();
        
        if prompt_keywords.len() > 0 {
            let relevance_ratio = relevant_count as f32 / prompt_keywords.len() as f32;
            score = (score as f32 + relevance_ratio * 30.0) as u8;
        }
        
        // Length reasonableness
        if output.token_count > 0 && output.token_count < 5000 {
            score = score.saturating_add(10);
        }
        
        // Basic coherence (contains complete sentences)
        if output.content.ends_with('.') || output.content.ends_with('!') || output.content.ends_with('?') {
            score = score.saturating_add(10);
        }
        
        QualityScore(score.min(100))
    }
    
    pub fn validate(_policy: &Policy, prompt: &Prompt, output: &Output) -> bool {
        let quality = Self::assess_quality(prompt, output);
        quality.meets_threshold(&QualityScore::threshold())
    }
}
