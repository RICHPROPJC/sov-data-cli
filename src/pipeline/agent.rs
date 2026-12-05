use anyhow::{Context, Result};
use reqwest::Client;
use serde_json::{json, Value};
use std::time::Duration;

fn mars_url() -> String {
    std::env::var("SOV_MARS_URL")
        .unwrap_or_else(|_| "http://127.0.0.1:8086/v1/chat/completions".to_string())
}
fn search_url() -> String {
    std::env::var("SOV_SEARCH_URL")
        .unwrap_or_else(|_| "http://127.0.0.1:8889/search".to_string())
}
const MAX_STEPS: usize = 12;
const MAX_TOKENS: u32 = 2048;

fn tools_definition() -> Value {
    json!([
        {
            "type": "function",
            "function": {
                "name": "text_search",
                "description": "Search the web for information",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "query": {"type": "string", "description": "Search query"}
                    },
                    "required": ["query"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "image_crop",
                "description": "Crop a region of the image to zoom in for closer inspection",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "bbox": {
                            "type": "array",
                            "items": {"type": "number"},
                            "description": "[x1, y1, x2, y2] normalized coordinates 0-100"
                        }
                    },
                    "required": ["bbox"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "image_search",
                "description": "Search for similar images on the web",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "image": {"type": "string", "description": "Image reference"}
                    },
                    "required": ["image"]
                }
            }
        }
    ])
}

pub async fn run_agent(mission: &str, namespace: Option<String>, agent: Option<String>) -> Result<Value> {
    println!("🕵️ Agent MARS initialized. Mission: {}", mission);

    let client = Client::builder()
        .timeout(Duration::from_secs(300))
        .build()?;

    let mut messages = vec![
        json!({"role": "system", "content": "You are an autonomous research agent. Use the provided tools to find information. Give your final answer enclosed in <answer> tags."}),
        json!({"role": "user", "content": mission})
    ];

    for step in 1..=MAX_STEPS {
        println!("\n--- Agent Step {} ---", step);

        let payload = json!({
            "model": "mars",
            "messages": messages,
            "tools": tools_definition(),
            "temperature": 0.1,
            "max_tokens": MAX_TOKENS
        });

        let res = client.post(mars_url())
            .json(&payload)
            .send()
            .await
            .context("Failed to contact MARS API")?;

        let res_json: Value = res.json().await?;
        let choice = &res_json["choices"][0];
        let finish = choice["finish_reason"].as_str().unwrap_or("");
        let msg = &choice["message"];

        // Extract text content
        let content = msg["content"].as_str().unwrap_or("").trim().to_string();
        let tool_calls = msg.get("tool_calls");

        if !content.is_empty() {
            println!("🤖 [MARS]: {}", if content.len() > 300 { &content[..300] } else { &content });
        }

        // Check for final answer
        if content.contains("<answer>") {
            let start = content.find("<answer>").unwrap();
            let answer = content[start..].to_string();
            println!("\n✅ Mission Accomplished!");

            if let Some(ref ns) = namespace {
                println!("💾 Storing into Qdrant namespace '{}'...", ns);
                let _ = crate::memory::store(ns, &answer, 0.9, agent.clone()).await;
            }

            // Push final assistant message
            messages.push(msg.clone());

            return Ok(json!({
                "status": "success",
                "action": "agent_completed",
                "steps_taken": step,
                "final_answer": answer
            }));
        }

        // Handle tool calls (finish_reason == "tool_calls")
        if finish == "tool_calls" {
            if let Some(calls) = tool_calls.and_then(|t| t.as_array()) {
                messages.push(msg.clone());

                for tc in calls {
                    let tc_id = tc["id"].as_str().unwrap_or("");
                    let fn_name = tc["function"]["name"].as_str().unwrap_or("");
                    let fn_args = tc["function"]["arguments"].as_str().unwrap_or("{}");

                    println!("🔧 Tool: {}({})", fn_name, fn_args);

                    let observation = match fn_name {
                        "text_search" => execute_text_search(&client, fn_args).await,
                        "image_crop" => execute_image_crop(fn_args).await,
                        "image_search" => execute_image_search(&client, fn_args).await,
                        _ => format!("Unknown tool: {}", fn_name),
                    };

                    println!("📄 Observation: {}", if observation.len() > 200 { &observation[..200] } else { &observation });

                    messages.push(json!({
                        "role": "tool",
                        "content": observation,
                        "tool_call_id": tc_id
                    }));
                }
                continue;
            }
        }

        // Handle length (max_tokens exceeded) or stop without answer
        messages.push(msg.clone());
        messages.push(json!({"role": "user", "content": "Continue your analysis. Use a tool or provide the final <answer>."}));
    }

    Ok(json!({"status": "error", "message": "Max steps reached without <answer>"}))
}

async fn execute_text_search(client: &Client, args_str: &str) -> String {
    let args: Value = match serde_json::from_str(args_str) {
        Ok(v) => v,
        Err(e) => return format!("Failed to parse arguments: {}", e),
    };
    let query = match args["query"].as_str() {
        Some(q) => q,
        None => return "Missing 'query' parameter".to_string(),
    };

    let url = format!("{}?q={}", search_url(), urlencoding::encode(query));
    match client.get(&url).timeout(Duration::from_secs(30)).send().await {
        Ok(res) => match res.json::<Value>().await {
            Ok(json) => {
                if let Some(results) = json["results"].as_array() {
                    let items: Vec<Value> = results.iter().take(3).map(|item| {
                        json!({
                            "title": item["title"].as_str().unwrap_or(""),
                            "url": item["url"].as_str().unwrap_or(""),
                            "content": item["content"].as_str().unwrap_or("")
                        })
                    }).collect();
                    if items.is_empty() {
                        "No results found.".to_string()
                    } else {
                        serde_json::to_string_pretty(&items).unwrap_or_else(|_| "Failed to format results".to_string())
                    }
                } else {
                    "No results found.".to_string()
                }
            }
            Err(_) => "Failed to parse search results".to_string(),
        },
        Err(e) => format!("Search request failed: {}", e),
    }
}

async fn execute_image_crop(args_str: &str) -> String {
    let args: Value = match serde_json::from_str(args_str) {
        Ok(v) => v,
        Err(e) => return format!("Failed to parse arguments: {}", e),
    };
    let bbox = match args["bbox"].as_array() {
        Some(b) => b.iter().filter_map(|v| v.as_f64()).collect::<Vec<_>>(),
        None => return "Missing 'bbox' parameter".to_string(),
    };
    if bbox.len() != 4 {
        return format!("bbox requires 4 values, got {}", bbox.len());
    }
    // TODO: actual image cropping with image crate
    format!("Cropped region [{:.1}, {:.1}, {:.1}, {:.1}]. Image cropping backend not yet connected.", bbox[0], bbox[1], bbox[2], bbox[3])
}

async fn execute_image_search(client: &Client, args_str: &str) -> String {
    let args: Value = match serde_json::from_str(args_str) {
        Ok(v) => v,
        Err(e) => return format!("Failed to parse arguments: {}", e),
    };
    // Use SearXNG image search as backend
    let query = "similar image";
    let url = format!("{}?q={}&format=json&categories=images", search_url(), urlencoding::encode(query));
    match client.get(&url).timeout(Duration::from_secs(30)).send().await {
        Ok(res) => match res.json::<Value>().await {
            Ok(json) => {
                if let Some(results) = json["results"].as_array() {
                    let items: Vec<Value> = results.iter().take(3).map(|item| {
                        json!({
                            "title": item["title"].as_str().unwrap_or(""),
                            "url": item["url"].as_str().unwrap_or(""),
                            "thumbnail": item["thumbnail_src"].as_str().unwrap_or("")
                        })
                    }).collect();
                    if items.is_empty() { "No similar images found.".to_string() }
                    else { serde_json::to_string_pretty(&items).unwrap_or_else(|_| "Format error".to_string()) }
                } else { "No results.".to_string() }
            }
            Err(_) => "Failed to parse image search results".to_string(),
        },
        Err(e) => format!("Image search failed: {}", e),
    }
}
