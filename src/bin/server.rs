use actix_web::{web, App, HttpServer, HttpResponse, Responder};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

use sure_gen::{InsuranceEngine, Prompt, Premium, Output};

struct AppState {
    engine: Mutex<InsuranceEngine>,
}

#[derive(Deserialize)]
struct CreatePolicyRequest {
    prompt: String,
    premium: u64,
}

#[derive(Deserialize)]
struct InferenceRequest {
    policy_id: u64,
    output: String,
    token_count: u32,
}

#[derive(Serialize)]
struct PolicyResponse {
    id: u64,
    premium: u64,
    status: String,
}

#[derive(Serialize)]
struct BlockView {
    index: u64,
    timestamp: String,
    hash: String,
    data: String,
}

#[derive(Serialize)]
struct ChainResponse {
    length: usize,
    valid: bool,
    blocks: Vec<BlockView>,
}

async fn create_policy(
    state: web::Data<AppState>,
    req: web::Json<CreatePolicyRequest>,
) -> impl Responder {
    let mut engine = state.engine.lock().unwrap();
    
    let prompt = Prompt {
        template: req.prompt.clone(),
        parameters: serde_json::json!({}),
    };
    
    let policy = engine.purchase_policy(&prompt, Premium(req.premium));
    
    HttpResponse::Ok().json(PolicyResponse {
        id: policy.id,
        premium: policy.premium.0,
        status: "Active".into(),
    })
}

async fn process_inference(
    state: web::Data<AppState>,
    req: web::Json<InferenceRequest>,
) -> impl Responder {
    let mut engine = state.engine.lock().unwrap();
    
    let output = Output {
        content: req.output.clone(),
        token_count: req.token_count,
    };
    
    let prompt = Prompt {
        template: "".into(),
        parameters: serde_json::json!({}),
    };
    
    let is_valid = engine.process_inference(req.policy_id, &prompt, &output);
    
    HttpResponse::Ok().json(serde_json::json!({
        "valid": is_valid,
        "message": if is_valid { "Quality validated" } else { "Claimable" }
    }))
}

async fn get_blockchain(state: web::Data<AppState>) -> impl Responder {
    let engine = state.engine.lock().unwrap();
    let chain = &engine.blockchain;
    
    let blocks: Vec<BlockView> = chain.chain.iter().map(|b| {
        let data_str = match &b.data {
            sure_gen::BlockData::PolicyCreated { policy_id, prompt_hash, premium } => 
                format!("Policy #{} created, premium: {}, hash: {}", policy_id, premium, prompt_hash),
            sure_gen::BlockData::InferenceCompleted { policy_id, output_hash, quality_score } => 
                format!("Policy #{} inference, quality: {}, hash: {}", policy_id, quality_score, output_hash),
            sure_gen::BlockData::ClaimSubmitted { policy_id, payout_amount, reason } => 
                format!("Policy #{} claim: {} - {}", policy_id, payout_amount, reason),
        };
        
        BlockView {
            index: b.index,
            timestamp: b.timestamp.format("%Y-%m-%d %H:%M:%S").to_string(),
            hash: b.hash.chars().take(16).collect(),
            data: data_str,
        }
    }).collect();
    
    HttpResponse::Ok().json(ChainResponse {
        length: chain.chain.len(),
        valid: chain.is_valid(),
        blocks,
    })
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("Server running at http://localhost:8080");
    println!("API endpoints:");
    println!("   POST /api/policy");
    println!("   POST /api/inference");
    println!("   GET  /api/chain");
    
    HttpServer::new(|| {
        App::new()
            .app_data(web::Data::new(AppState {
                engine: Mutex::new(InsuranceEngine::new()),
            }))
            .route("/api/policy", web::post().to(create_policy))
            .route("/api/inference", web::post().to(process_inference))
            .route("/api/chain", web::get().to(get_blockchain))
            .route("/", web::get().to(index))
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}

async fn index() -> impl Responder {
    HttpResponse::Ok()
        .content_type("text/html")
        .body(include_str!("../../static/index.html"))
}
