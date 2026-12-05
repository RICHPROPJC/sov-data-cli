use anyhow::{Context, Result};
use reqwest::Url;
use scraper::{Html, Selector};
use serde_json::{json, Value};
use std::collections::{HashSet, VecDeque};
use std::time::Instant;
use tokio::sync::mpsc;

pub async fn run_spider(
    seed: &str,
    keyword: &str,
    max_pages: usize,
    namespace: Option<String>,
    agent: Option<String>,
) -> Result<Value> {
    println!("🕷️ Initializing RAM Spider Swarm. Seed: {}, Target: '{}'", seed, keyword);
    let start_time = Instant::now();

    // Create the Swarm Channel for the FastReviewer (100 buffer size)
    let (tx, mut rx) = mpsc::channel::<(String, String, String, Option<String>, Option<String>)>(100);

    // Spawn the Background Swarm Manager
    let swarm_handle = tokio::spawn(async move {
        let mut processed_count = 0;
        let mut hit_count = 0;
        
        while let Some((url_str, kw, text_buffer, ns, agent_opt)) = rx.recv().await {
            processed_count += 1;
            println!("🔍 [Swarm Worker] FastReviewing {}...", url_str);
            
            match crate::pipeline::llm::fast_review_text(&kw, &text_buffer).await {
                Ok(review_output) => {
                    let review_lower = review_output.to_lowercase();
                    if review_lower.starts_with("yes") || review_lower.contains("<evidence>") {
                        hit_count += 1;
                        println!("🎯 [Swarm Worker] TARGET HIT! [{}]. FastReview says YES! Asking MARS to summarize...", url_str);
                        
                        // Extract just the evidence if possible
                        let mut content_to_summarize = text_buffer;
                        if let Some(start) = review_output.find("<evidence>") {
                            if let Some(end) = review_output.find("</evidence>") {
                                content_to_summarize = review_output[start + 10..end].to_string();
                            } else {
                                content_to_summarize = review_output[start + 10..].to_string();
                            }
                        }

                        if let Some(ns_val) = &ns {
                            match crate::pipeline::llm::summarize_text(&content_to_summarize).await {
                                Ok(summary) => {
                                    println!("🧠 [Swarm Worker] MARS Summarized! Storing into Qdrant...");
                                    let _ = crate::memory::store(ns_val, &summary, 0.9, agent_opt.clone()).await;
                                }
                                Err(e) => {
                                    println!("⚠️ [Swarm Worker] MARS Summarization failed: {}", e);
                                }
                            }
                        }
                    } else {
                        println!("🗑️ [Swarm Worker] FastReview says NO. Dropping [{}].", url_str);
                    }
                }
                Err(e) => {
                    println!("⚠️ [Swarm Worker] FastReview API failed: {}", e);
                }
            }
        }
        (processed_count, hit_count)
    });

    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();
    
    // Normalize and enqueue seed
    if let Ok(url) = Url::parse(seed) {
        let url_str = url.to_string();
        visited.insert(url_str.clone());
        queue.push_back(url_str);
    } else {
        return Err(anyhow::anyhow!("Invalid seed URL"));
    }

    let client = reqwest::Client::builder()
        .user_agent("Sovereign-Spider/1.0")
        .timeout(std::time::Duration::from_secs(5))
        .build()?;

    let mut crawled_count = 0;
    let concurrency = 10; // Process 10 pages concurrently

    while !queue.is_empty() && crawled_count < max_pages {
        let mut batch = Vec::new();
        // Dequeue a batch of URLs
        while batch.len() < concurrency && !queue.is_empty() {
            if let Some(u) = queue.pop_front() {
                batch.push(u);
            }
        }
        
        let batch_size = batch.len();
        println!("🚀 Firing {} concurrent crawler threads... (Crawled: {}/{})", batch_size, crawled_count, max_pages);
        
        let mut tasks = Vec::new();
        for url_str in batch {
            let client = client.clone();
            tasks.push(tokio::spawn(async move {
                let res = client.get(&url_str).send().await?;
                let text = res.text().await?;
                Ok::<_, anyhow::Error>((url_str, text))
            }));
        }

        let results = futures::future::join_all(tasks).await;
        
        for r in results {
            if let Ok(Ok((url_str, html))) = r {
                crawled_count += 1;
                
                let mut text_buffer = String::new();
                let mut new_links = Vec::new();

                // Scope to ensure Html is dropped before await
                {
                    let document = Html::parse_document(&html);
                    let selector_body = Selector::parse("body").unwrap();
                    for el in document.select(&selector_body) {
                        for text_node in el.text() {
                            text_buffer.push_str(text_node.trim());
                            text_buffer.push(' ');
                        }
                    }

                    let selector_a = Selector::parse("a").unwrap();
                    let base_url = Url::parse(&url_str).unwrap();
                    for el in document.select(&selector_a) {
                        if let Some(href) = el.value().attr("href") {
                            if let Ok(new_url) = base_url.join(href) {
                                if new_url.scheme() == "http" || new_url.scheme() == "https" {
                                    let mut clean_url = new_url.clone();
                                    clean_url.set_fragment(None);
                                    new_links.push(clean_url.to_string());
                                }
                            }
                        }
                    }
                } // document dropped here!

                // If it loosely hits the keyword, send it to the Swarm!
                let text_lower = text_buffer.to_lowercase();
                if text_lower.contains(&keyword.to_lowercase()) {
                    // Non-blocking send to the Swarm Manager
                    let _ = tx.send((url_str.clone(), keyword.to_string(), text_buffer, namespace.clone(), agent.clone())).await;
                }

                // Enqueue new links
                for clean_str in new_links {
                    if !visited.contains(&clean_str) && visited.len() < 100000 {
                        visited.insert(clean_str.clone());
                        queue.push_back(clean_str);
                    }
                }
            }
        }
    }

    // Crawling is done, drop the sender to close the channel
    drop(tx);
    
    println!("🕷️ Spider crawling finished. Waiting for Swarm Manager to process remaining queue...");
    let (processed_count, hit_count) = swarm_handle.await?;

    let elapsed = start_time.elapsed().as_secs_f64();
    println!("🕷️ Spider run completed in {:.2}s. Crawled: {}, FastReviewed: {}, Target Hits: {}, Discovered URLs in RAM: {}", elapsed, crawled_count, processed_count, hit_count, visited.len());

    Ok(json!({
        "status": "success",
        "action": "spider_completed",
        "pages_crawled": crawled_count,
        "fast_reviewed": processed_count,
        "hits": hit_count,
        "ram_urls_discovered": visited.len(),
        "time_seconds": elapsed,
    }))
}
