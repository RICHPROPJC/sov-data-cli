use anyhow::{Context, Result};
use serde_json::{json, Value};
use scraper::{Html, Selector};

pub async fn process_web(url: &str) -> Result<Value> {
    println!("Crawling and compressing DOM for: {}", url);
    
    // 1. [Extract] Fetch HTML using reqwest
    let client = reqwest::Client::builder()
        .user_agent("Sovereign-Swarm-Data-Worker/1.0")
        .build()?;
        
    let res = client.get(url).send().await.context("Failed to fetch URL")?;
    let html_content = res.text().await.context("Failed to read HTML text")?;
    
    // 2. [Compress] Scrape text content and strip out scripts/styles
    let document = Html::parse_document(&html_content);
    let selector = Selector::parse("p, article, main").unwrap();
    
    let mut text_buffer = String::new();
    
    // Simplistic text extraction focusing on paragraphs to avoid nav menus
    for element in document.select(&selector) {
        for text_node in element.text() {
            let chunk = text_node.trim();
            if !chunk.is_empty() {
                text_buffer.push_str(chunk);
                text_buffer.push(' ');
            }
        }
    }
    
    // Truncate to a reasonable limit just to simulate compression
    let preview: String = text_buffer.chars().take(500).collect();
    let full_text: String = text_buffer.chars().take(20000).collect(); // Safe limit for LLM context
    
    // 3. [Return Contract] We can either store it in Qdrant or return it to Agent
    Ok(json!({
        "status": "success",
        "action": "web_compressed",
        "url": url,
        "content_length": text_buffer.len(),
        "content_preview": preview,
        "content_full": full_text
    }))
}

pub async fn process_batch(urls: Vec<String>, namespace: Option<String>, agent: Option<String>) -> Result<Value> {
    println!("Starting concurrent batch crawl for {} URLs...", urls.len());
    let start_time = std::time::Instant::now();

    // Create a vector of futures (spawning each request on a separate Tokio task)
    let mut tasks = Vec::new();
    for url in urls {
        let ns = namespace.clone();
        let ag = agent.clone();
        tasks.push(tokio::spawn(async move {
            let res = process_web(&url).await;
            if let Ok(data) = &res {
                if let Some(n) = ns {
                    let content = data["content_preview"].as_str().unwrap_or("");
                    let _ = crate::memory::store(&n, content, 0.5, ag).await;
                }
            }
            res
        }));
    }

    // Await all tasks concurrently
    let results = futures::future::join_all(tasks).await;
    
    let mut successes = 0;
    let mut failures = 0;
    
    for r in results {
        match r {
            Ok(Ok(_)) => successes += 1,
            _ => failures += 1,
        }
    }

    let elapsed = start_time.elapsed().as_secs_f64();
    println!("Batch completed in {:.2} seconds! ({} success, {} failed)", elapsed, successes, failures);

    Ok(json!({
        "status": "success",
        "action": "batch_crawled",
        "urls_processed": successes + failures,
        "success": successes,
        "failed": failures,
        "time_seconds": elapsed,
    }))
}
