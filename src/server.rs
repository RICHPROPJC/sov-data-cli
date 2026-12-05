use anyhow::Result;
use axum::{
    routing::{get, post, delete},
    Router, Json, extract::{Query, Path},
};
use serde::{Deserialize};
use serde_json::Value;
use tower_http::cors::CorsLayer;
use tower_http::services::ServeDir;

#[derive(Deserialize)]
struct ListQuery {
    namespace: String,
    limit: Option<usize>,
    offset: Option<usize>,
}

#[derive(Deserialize)]
struct SearchQuery {
    namespace: String,
    query: String,
    top_k: Option<usize>,
}

#[derive(Deserialize)]
struct SpiderRequest {
    seed: String,
    keyword: String,
    max_pages: Option<usize>,
    namespace: Option<String>,
    agent: Option<String>,
}

#[derive(Deserialize)]
struct StoreQuery {
    namespace: String,
    content: String,
    importance: Option<f64>,
    agent: Option<String>,
}

pub async fn run_server(port: u16) -> Result<Value> {
    let app = Router::new()
        // API Routes
        .route("/api/memories", get(list_memories).post(store_memory))
        .route("/api/memories/{id}", delete(delete_memory))
        .route("/api/spider", post(trigger_spider))
        .route("/api/search", get(search_memories))
        // OpenAI-compatible embeddings（08-25 加：俾 ViMax novel retrieval 等.consumer 直指呢度，
        // 能力源＝本 daemon 內置 fastembed BGE——底層一處，唔另起服務）
        .route("/v1/embeddings", post(openai_embeddings))
        .route("/v1/rerank", post(openai_rerank))
        .route("/v1/models", get(openai_models))
        // Serve the dashboard (React/Vite build output)
        .fallback_service(ServeDir::new("ui/dist"))
        .layer(CorsLayer::permissive());

    let addr = format!("0.0.0.0:{}", port);
    println!("🚀 Starting Sovereign Swarm API & Dashboard on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(serde_json::json!({
        "status": "success",
        "action": "server_stopped"
    }))
}

/// OpenAI-compatible POST /v1/embeddings — input 可以係 string 或 string[]
async fn openai_embeddings(Json(payload): Json<Value>) -> Json<Value> {
    let inputs: Vec<String> = match &payload["input"] {
        Value::String(s) => vec![s.clone()],
        Value::Array(arr) => arr
            .iter()
            .filter_map(|v| v.as_str().map(String::from))
            .collect(),
        _ => {
            return Json(serde_json::json!({
                "error": {"message": "input must be a string or an array of strings", "type": "invalid_request_error"}
            }))
        }
    };
    if inputs.is_empty() {
        return Json(serde_json::json!({
            "error": {"message": "input must not be empty", "type": "invalid_request_error"}
        }));
    }
    let mut data = Vec::with_capacity(inputs.len());
    for (i, text) in inputs.iter().enumerate() {
        match crate::embedding::generate_embeddings(text).await {
            Ok(vec) => data.push(serde_json::json!({
                "object": "embedding", "index": i, "embedding": vec
            })),
            Err(e) => {
                return Json(serde_json::json!({
                    "error": {"message": format!("embedding failed: {e}"), "type": "server_error"}
                }))
            }
        }
    }
    let model = payload.get("model").cloned().unwrap_or(serde_json::json!("bge-fastembed"));
    Json(serde_json::json!({"object": "list", "data": data, "model": model}))
}

/// OpenAI-compatible GET /v1/models（保 config 探測用）
async fn openai_models() -> Json<Value> {
    Json(serde_json::json!({
        "object": "list",
        "data": [
            {"id": "bge-fastembed", "object": "model", "owned_by": "sov-data"},
            {"id": "qwen-listwise-rerank", "object": "model", "owned_by": "sov-data"}
        ]
    }))
}

/// siliconflow-compatible POST /v1/rerank（ViMax RerankerBgeSiliconapi 指呢度；後端 Qwen listwise）
async fn openai_rerank(Json(payload): Json<Value>) -> Json<Value> {
    let query = payload["query"].as_str().unwrap_or("").to_string();
    let docs: Vec<String> = match &payload["documents"] {
        Value::Array(arr) => arr.iter().filter_map(|v| v.as_str().map(String::from)).collect(),
        _ => Vec::new(),
    };
    if query.trim().is_empty() || docs.is_empty() {
        return Json(serde_json::json!({
            "error": {"message": "query (string) and documents (string[]) are required", "type": "invalid_request_error"}
        }));
    }
    let top_n = payload["top_n"].as_u64().map(|n| n as usize).unwrap_or(docs.len());
    let model = payload.get("model").cloned().unwrap_or(serde_json::json!("qwen-listwise-rerank"));
    match crate::rerank::rerank(&query, &docs, top_n).await {
        Ok(mut v) => {
            v["model"] = model;
            Json(v)
        }
        Err(e) => Json(serde_json::json!({
            "error": {"message": format!("rerank failed: {e}"), "type": "server_error"}
        })),
    }
}

async fn search_memories(Query(params): Query<SearchQuery>) -> Json<Value> {
    let top_k = params.top_k.unwrap_or(5);
    match crate::memory::query(&params.namespace, &params.query, top_k).await {
        Ok(v) => Json(v),
        Err(e) => Json(serde_json::json!({ "status": "error", "message": e.to_string() })),
    }
}

async fn store_memory(Json(payload): Json<StoreQuery>) -> Json<Value> {
    let importance = payload.importance.unwrap_or(1.0);
    match crate::memory::store(&payload.namespace, &payload.content, importance, payload.agent).await {
        Ok(v) => Json(v),
        Err(e) => Json(serde_json::json!({ "status": "error", "message": e.to_string() })),
    }
}

async fn list_memories(Query(params): Query<ListQuery>) -> Json<Value> {
    let limit = params.limit.unwrap_or(50);
    let offset = params.offset.unwrap_or(0);
    
    match crate::memory::list(&params.namespace, limit, offset).await {
        Ok(v) => Json(v),
        Err(e) => Json(serde_json::json!({ "status": "error", "message": e.to_string() })),
    }
}

async fn delete_memory(Path(id): Path<String>, Query(params): Query<ListQuery>) -> Json<Value> {
    match crate::memory::delete(&params.namespace, &id).await {
        Ok(v) => Json(v),
        Err(e) => Json(serde_json::json!({ "status": "error", "message": e.to_string() })),
    }
}

async fn trigger_spider(Json(payload): Json<SpiderRequest>) -> Json<Value> {
    let max_pages = payload.max_pages.unwrap_or(20);
    // Note: We spawn the spider in the background so we don't block the HTTP request
    let seed = payload.seed.clone();
    let keyword = payload.keyword.clone();
    let namespace = payload.namespace.clone();
    let agent = payload.agent.clone();
    
    tokio::spawn(async move {
        let _ = crate::pipeline::spider::run_spider(&seed, &keyword, max_pages, namespace, agent).await;
    });

    Json(serde_json::json!({
        "status": "success",
        "message": "Spider swarm launched in the background",
        "seed": payload.seed,
    }))
}
