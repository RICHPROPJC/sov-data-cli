use anyhow::{Context, Result};
use fastembed::{TextEmbedding, InitOptions, EmbeddingModel};
use std::sync::{OnceLock, Mutex};

static MODEL: OnceLock<Mutex<TextEmbedding>> = OnceLock::new();

/// CPU-based embedding execution using FastEmbed BGE-M3
pub async fn generate_embeddings(text: &str) -> Result<Vec<f32>> {
    // We are running this inside an async context, but fastembed is synchronous.
    // We'll initialize the model if it's not already loaded.
    
    let model_mutex = MODEL.get_or_init(|| {
        println!("⏳ Loading BGE-M3 Embedding Model natively into RAM...");
        let model = TextEmbedding::try_new(InitOptions::new(EmbeddingModel::BGELargeZHV15).with_show_download_progress(true))
            .expect("Failed to initialize BGE-M3 embedding model");
        Mutex::new(model)
    });

    // Extract embedding in a blocking task or just lock
    let mut model = model_mutex.lock().unwrap();
    let embeddings = model.embed(vec![text], None).context("Failed to generate embedding")?;
    
    if let Some(first) = embeddings.into_iter().next() {
        Ok(first)
    } else {
        Err(anyhow::anyhow!("FastEmbed returned empty result"))
    }
}
