pub mod sqlite;
pub mod fademem;

use anyhow::{Context, Result};
use chrono::Utc;
use serde_json::{json, Value};
use uuid::Uuid;
use std::path::Path;
use std::fs;

async fn get_db_path(namespace: &str) -> Result<String> {
    let data_dir = format!("./data/{}", namespace);
    fs::create_dir_all(&data_dir)?;
    Ok(format!("{}/memories.db", data_dir))
}

pub async fn store(namespace: &str, content: &str, importance: f64, agent: Option<String>) -> Result<Value> {
    let mem_id = uuid::Uuid::new_v4().to_string();
    let now = Utc::now().timestamp() as f64;
    
    // 1. Generate Embedding
    let vector = crate::embedding::generate_embeddings(content).await?;
    
    // 2. Prepare payload for Qdrant
    let mut payload = serde_json::json!({
        "namespace": namespace,
        "source": "sov-data-cli",
        "access_count": 0,
        "mem_id": &mem_id,
        "created_at": now,
        "content": content
    });
    
    if let Some(ref a) = agent {
        payload["agent"] = serde_json::Value::String(a.clone());
    }

    // 3. Upsert to Qdrant Vector DB
    crate::qdrant::upsert_vectors(namespace, vector, payload).await?;

    // 4. Store metadata in local SQLite
    let db_path = get_db_path(namespace).await?;
    let db = sqlite::MemorySqlite::new(&db_path)?;
    
    let mut metadata = serde_json::json!({});
    if let Some(ref a) = agent {
        metadata["agent"] = serde_json::Value::String(a.clone());
    }

    db.insert_memory(
        &mem_id,
        content,
        "[]", // empty tags
        importance,
        now,
        "sov-data-cli", // source
        &metadata.to_string(),
    )?;

    println!("🧠 Stored memory {} in namespace {}", mem_id, namespace);
    
    Ok(serde_json::json!({
        "status": "success",
        "action": "memory_stored",
        "id": mem_id,
        "namespace": namespace,
        "agent": agent
    }))
}

pub async fn query(namespace: &str, query_text: &str, top_k: usize) -> Result<Value> {
    println!("🔍 Querying MemBus namespace: {} for '{}'", namespace, query_text);
    
    // 1. Generate query embedding
    let query_vector = crate::embedding::generate_embeddings(query_text).await?;
    
    // 2. Search Qdrant
    let search_results = crate::qdrant::search_vectors(namespace, query_vector, top_k as u64).await?;
    
    // 3. Format results
    let mut formatted_results = Vec::new();
    for (i, res) in search_results.into_iter().enumerate() {
        let mut result_json = json!({
            "rank": i + 1,
            "id": res.get("mem_id").and_then(|v| v.as_str()).unwrap_or(""),
            "content": res.get("content").and_then(|v| v.as_str()).unwrap_or(""),
            "namespace": res.get("namespace").and_then(|v| v.as_str()).unwrap_or(""),
        });
        
        if let Some(agent) = res.get("agent") {
            result_json["agent"] = agent.clone();
        }
        
        formatted_results.push(result_json);
    }
    
    Ok(json!({
        "status": "success",
        "action": "memory_queried",
        "namespace": namespace,
        "results": formatted_results,
        "total": formatted_results.len()
    }))
}

pub async fn list(namespace: &str, limit: usize, offset: usize) -> Result<Value> {
    let data_dir = format!("./data/{}", namespace);
    let db_path = format!("{}/memories.db", data_dir);
    if !Path::new(&db_path).exists() {
        return Ok(json!({ "status": "success", "results": [] }));
    }

    let db = sqlite::MemorySqlite::new(&db_path)?;
    let memories = db.list_memories(limit, offset)?;

    Ok(json!({
        "status": "success",
        "action": "memory_listed",
        "namespace": namespace,
        "results": memories,
        "total": memories.len()
    }))
}

pub async fn delete(namespace: &str, id: &str) -> Result<Value> {
    let data_dir = format!("./data/{}", namespace);
    let db_path = format!("{}/memories.db", data_dir);
    if Path::new(&db_path).exists() {
        let db = sqlite::MemorySqlite::new(&db_path)?;
        db.delete_memory(id)?;
    }

    crate::qdrant::delete_vectors(namespace, id).await?;

    Ok(json!({
        "status": "success",
        "action": "memory_deleted",
        "namespace": namespace,
        "id": id
    }))
}

pub async fn decay(namespace: &str) -> Result<Value> {
    println!("Triggering decay for namespace: {}", namespace);
    Ok(json!({
        "status": "success",
        "action": "memory_decayed",
        "namespace": namespace,
        "removed": 0
    }))
}
