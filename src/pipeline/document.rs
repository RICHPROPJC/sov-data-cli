use anyhow::{Context, Result};
use serde_json::{json, Value};
use std::fs;

pub async fn process_document(path: &str) -> Result<Value> {
    println!("📄 Parsing document: {}", path);
    
    // 1. [Parse]
    let text = fs::read_to_string(path).context("Failed to read document file")?;
    
    // 2. [Chunking]
    let mut chunks = Vec::new();
    let mut current_chunk = String::new();
    for line in text.lines() {
        current_chunk.push_str(line);
        current_chunk.push('\n');
        
        if current_chunk.len() > 1000 {
            chunks.push(current_chunk.clone());
            current_chunk.clear();
        }
    }
    if !current_chunk.is_empty() {
        chunks.push(current_chunk);
    }
    
    println!("🔪 Document chunked into {} pieces", chunks.len());

    let namespace = format!("doc_{}", uuid::Uuid::new_v4().simple());
    
    // 3. [Embedding & Load] Call memory::store
    let mut stored_count = 0;
    for chunk in chunks {
        if chunk.trim().len() > 50 {
            let _ = crate::memory::store(&namespace, &chunk, 0.5, None).await;
            stored_count += 1;
        }
    }

    Ok(json!({
        "status": "success",
        "action": "document_processed",
        "path": path,
        "chunks_extracted": stored_count,
        "namespace": namespace
    }))
}
