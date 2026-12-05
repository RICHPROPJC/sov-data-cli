// /v1/rerank — siliconflow-compatible rerank（ViMax RerankerBgeSiliconapi 直接指呢度）。
// Backend: local OpenAI-compatible chat endpoint for listwise rerank.
// Override with QWEN_RERANK_URL / QWEN_RERANK_MODEL (model id string, not a host path).
use anyhow::{Context, Result};
use serde_json::{json, Value};

const DEFAULT_QWEN_URL: &str = "http://127.0.0.1:8000/v1/chat/completions";
const DEFAULT_QWEN_MODEL: &str = "qwen-rerank";

const MAX_DOCS: usize = 32; // prompt 預算閘：太多文檔會撐爆 LLM call
const MAX_DOC_CHARS: usize = 600;

fn qwen_url() -> String {
    std::env::var("QWEN_RERANK_URL").unwrap_or_else(|_| DEFAULT_QWEN_URL.to_string())
}

fn qwen_model() -> String {
    std::env::var("QWEN_RERANK_MODEL").unwrap_or_else(|_| DEFAULT_QWEN_MODEL.to_string())
}

/// 對 documents 按 query 相關度排序，返 siliconflow /rerank 形狀：
/// {"results":[{"index","relevance_score","document":{"text"}}]}
pub async fn rerank(query: &str, documents: &[String], top_n: usize) -> Result<Value> {
    if query.trim().is_empty() || documents.is_empty() {
        anyhow::bail!("query and documents must be non-empty");
    }
    let docs: Vec<&String> = documents.iter().take(MAX_DOCS).collect();

    let numbered = docs
        .iter()
        .enumerate()
        .map(|(i, d)| {
            let truncated = if d.chars().count() > MAX_DOC_CHARS {
                let s: String = d.chars().take(MAX_DOC_CHARS).collect();
                format!("{s}…")
            } else {
                d.to_string()
            };
            format!("[{i}] {truncated}")
        })
        .collect::<Vec<_>>()
        .join("\n");

    let system = "你是搜尋結果重排器（reranker）。根據 query 對文件評相關度分數（0.00-1.00，愈相關愈高）並排序。只輸出一行 JSON，唔准有其他文字。";
    let user = format!(
        "Query: {query}\n\n文件：\n{numbered}\n\n只輸出呢個 JSON 形狀（按分數由高至低列出全部文件）：\n{{\"results\":[{{\"index\":0,\"relevance_score\":0.95}},…]}}"
    );

    let body = json!({
        "model": qwen_model(),
        "messages": [
            {"role": "system", "content": system},
            {"role": "user", "content": user}
        ],
        "temperature": 0.0,
        "max_tokens": 2000,
        "chat_template_kwargs": {"enable_thinking": false}
    });

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(120))
        .build()?;
    let resp = client
        .post(&qwen_url())
        .json(&body)
        .send()
        .await
        .with_context(|| format!("POST {} failed", qwen_url()))?;
    if !resp.status().is_success() {
        anyhow::bail!("qwen returned HTTP {}: {}", resp.status(), resp.text().await.unwrap_or_default());
    }
    let payload: Value = resp.json().await.context("parse qwen response")?;
    let content = payload["choices"][0]["message"]["content"]
        .as_str()
        .context("qwen response missing content")?
        .trim()
        .to_string();

    let bare = strip_fences(&content);
    let parsed: Value = serde_json::from_str(&bare)
        .with_context(|| format!("rerank output not JSON: {}", content.chars().take(300).collect::<String>()))?;

    // 攞分數、由高至低排、補返 document.text、cut top_n
    let mut scored: Vec<(usize, f64)> = parsed["results"]
        .as_array()
        .context("rerank JSON missing results")?
        .iter()
        .filter_map(|r| {
            let idx = r["index"].as_u64()? as usize;
            let score = r["relevance_score"].as_f64()?;
            Some((idx, score))
        })
        .collect();
    if scored.is_empty() {
        anyhow::bail!("rerank JSON had no usable results");
    }
    scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

    let results: Vec<Value> = scored
        .into_iter()
        .filter(|(idx, _)| *idx < docs.len())
        .take(top_n.max(1))
        .map(|(idx, score)| {
            json!({
                "index": idx,
                "relevance_score": score,
                "document": {"text": docs[idx]}
            })
        })
        .collect();

    Ok(json!({
        "model": "qwen-listwise-rerank",
        "results": results,
        "tokens": payload.get("usage").cloned().unwrap_or(json!({"input_tokens": 0, "output_tokens": 0}))
    }))
}

/// Qwen 成日用 ```json 圍欄包住輸出——剝咗佢
fn strip_fences(s: &str) -> String {
    let t = s.trim();
    let without_prefix = t.strip_prefix("```json").or_else(|| t.strip_prefix("```")).unwrap_or(t);
    let without_suffix = without_prefix.strip_suffix("```").unwrap_or(without_prefix);
    without_suffix.trim().to_string()
}
