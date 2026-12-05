use anyhow::{Context, Result};
use serde_json::Value;

fn search_endpoint() -> String {
    std::env::var("SOV_SEARCH_URL").unwrap_or_else(|_| "http://127.0.0.1:8889".to_string())
}

pub async fn search_and_harvest(
    query: &str,
    limit: usize,
    namespace: Option<String>,
    agent: Option<String>,
) -> Result<Value> {
    println!("Step 1: Scouting the web for '{}' via search gateway...", query);

    let base = search_endpoint().trim_end_matches('/').to_string();
    // Prefer a SearXNG-style JSON endpoint; SOV_SEARCH_URL may be a gateway root.
    let search_url = if base.contains("/search") {
        format!("{}?q={}&format=json", base, urlencoding::encode(query))
    } else {
        format!("{}/search?q={}&format=json", base, urlencoding::encode(query))
    };

    let client = reqwest::Client::new();
    let res = client
        .get(&search_url)
        .send()
        .await
        .context("Failed to contact search endpoint (set SOV_SEARCH_URL)")?;

    let json: Value = res.json().await.context("Failed to parse search JSON")?;

    let mut target_urls = Vec::new();
    if let Some(results) = json["results"].as_array() {
        for item in results.iter().take(limit) {
            if let Some(url) = item["url"].as_str() {
                target_urls.push(url.to_string());
                println!("- Found URL: {}", url);
            }
        }
    }

    if target_urls.is_empty() {
        println!("No URLs found for query.");
        return Ok(serde_json::json!({"status": "error", "message": "No results found"}));
    }

    println!(
        "Step 2: Activating Concurrent Harvester for {} URLs...",
        target_urls.len()
    );
    crate::pipeline::web::process_batch(target_urls, namespace, agent).await
}
