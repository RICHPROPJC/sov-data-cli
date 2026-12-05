use anyhow::{Context, Result};
use serde_json::{json, Value};
use std::time::Instant;

fn summarize_url() -> String {
    std::env::var("SOV_SUMMARIZE_URL")
        .unwrap_or_else(|_| "http://127.0.0.1:8083/v1/chat/completions".to_string())
}
fn summarize_model() -> String {
    std::env::var("SOV_SUMMARIZE_MODEL").unwrap_or_else(|_| "qwen-summarize".to_string())
}
fn review_url() -> String {
    std::env::var("SOV_REVIEW_URL")
        .unwrap_or_else(|_| "http://127.0.0.1:8093/v1/chat/completions".to_string())
}
fn review_model() -> String {
    std::env::var("SOV_REVIEW_MODEL").unwrap_or_else(|_| "qwen-review".to_string())
}

pub async fn summarize_text(text: &str) -> Result<String> {
    println!("🧠 Sending {} chars to Qwen3.5-9B (Port 8083) for summarization...", text.len());
    let start_time = Instant::now();

    let safe_text: String = text.chars().take(12000).collect();

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(300))
        .build()?;

    let payload = json!({
        "model": summarize_model(),
        "messages": [
            {
                "role": "system",
                "content": "You are a professional intelligence analyst. Summarize the following web content into a dense, highly informative 300-word summary containing only hard facts, names, and numbers. Ignore navigation menus or ads."
            },
            {
                "role": "user",
                "content": safe_text
            }
        ],
        "temperature": 0,
        "max_tokens": 4000,
        "enable_thinking": false
    });

    let res = client.post(summarize_url())
        .json(&payload)
        .send()
        .await
        .context("Failed to contact Qwen3.5-9B API")?;

    let resp: Value = res.json().await.context("Failed to parse JSON")?;
    let elapsed = start_time.elapsed().as_secs_f64();

    if let Some(content) = resp["choices"][0]["message"]["content"].as_str() {
        println!("✅ Summarization completed in {:.2}s", elapsed);
        Ok(content.to_string())
    } else {
        Err(anyhow::anyhow!("Invalid response from Qwen3.5-9B: {}", resp))
    }
}

pub async fn fast_review_text(keyword: &str, text: &str) -> Result<String> {
    let start_time = Instant::now();

    let safe_text: String = text.chars().take(4000).collect();

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()?;

    let instruction = "Judge if the document is relevant to the query. Reply \"yes\" or \"no\".\nOn \"yes\", also emit:\n<evidence>Self-contained rewrite of the query-relevant content. Rules:\n- Faithful: rephrase only; add or infer nothing.\n- Self-contained: evidence alone must fully answer the query.\n- Concise: drop query-irrelevant background.\n- Verbatim (no translation): proper nouns, terms, abbreviations, numbers, dates, code, URLs.\n- Output language: multilingual doc -> query's language; else doc's language.</evidence>";

    let prompt = format!("Query: {}\nDocument: {}", keyword, safe_text);

    let payload = json!({
        "model": review_model(),
        "messages": [
            {
                "role": "system",
                "content": "Judge whether the Document meets the requirements based on the Query and the Instruct provided."
            },
            {
                "role": "user",
                "content": format!("<Instruct>: {}\n{}", instruction, prompt)
            }
        ],
        "temperature": 0,
        "max_tokens": 256,
        "enable_thinking": false
    });

    let res = client.post(review_url())
        .json(&payload)
        .send()
        .await
        .context("Failed to contact FastReviewer API on 8093")?;

    let resp: Value = res.json().await.context("Failed to parse FastReviewer JSON")?;
    let elapsed = start_time.elapsed().as_secs_f64();

    if let Some(content) = resp["choices"][0]["message"]["content"].as_str() {
        println!("⚡ FastReview completed in {:.2}s", elapsed);
        Ok(content.to_string())
    } else {
        Err(anyhow::anyhow!("Invalid response from FastReviewer: {}", resp))
    }
}
