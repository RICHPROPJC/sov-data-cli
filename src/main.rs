use clap::{Parser, Subcommand};
use serde_json::Value;

pub mod schemas;
pub mod pipeline;
pub mod embedding;
pub mod rerank;
pub mod qdrant;
pub mod memory;
pub mod server;

use schemas::{CliResponse, exit_with_response};

#[derive(Parser)]
#[command(name = "sov-data-cli")]
#[command(about = "Sovereign Data Processing CLI (Runs on NUMA 1, exports CliResponse)", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Process a video (download -> extract keyframes -> STT -> embedding -> qdrant)
    Video {
        /// URL of the video (YouTube or local file path)
        #[arg(short, long)]
        url: String,
        
        /// Output directory for extracted frames (e.g. /tmp/sov-video)
        #[arg(short, long)]
        output_dir: String,
    },
    
    /// Process a document (parse -> chunk -> embedding -> qdrant)
    Document {
        /// Path to the document
        #[arg(short, long)]
        path: String,
    },
    
    /// High-speed Web Crawler (extract DOM -> compress to markdown/text)
    Web {
        /// URL to crawl
        #[arg(short, long)]
        url: String,
        
        /// Optional namespace to store the crawled memory directly into MemBus
        #[arg(long)]
        store_memory: Option<String>,

        #[arg(long)]
        agent: Option<String>,
    },
    
    /// Concurrent Batch Crawler (fetch multiple URLs concurrently)
    BatchWeb {
        /// Comma-separated list of URLs
        #[arg(short, long)]
        urls: String,
        
        /// Optional namespace to store the crawled memories
        #[arg(long)]
        store_memory: Option<String>,

        #[arg(long)]
        agent: Option<String>,
    },

    /// Search engine discovery + automatic batch crawling
    SearchHarvest {
        /// Search query (e.g. "SenseTime latest news")
        #[arg(short, long)]
        query: String,
        
        /// Number of top links to crawl
        #[arg(short, long, default_value_t = 5)]
        limit: usize,
        
        /// Namespace to store the crawled memories
        #[arg(long)]
        store_memory: Option<String>,

        #[arg(long)]
        agent: Option<String>,
    },
    
    /// Autonomous RAM Spider (Infinite BFS crawler)
    Spider {
        /// Seed URL to start crawling from
        #[arg(long)]
        seed: String,
        
        /// Target keyword to filter before embedding
        #[arg(long)]
        keyword: String,
        
        /// Maximum number of pages to crawl
        #[arg(long, default_value_t = 20)]
        max_pages: usize,
        
        /// Namespace to store matching pages
        #[arg(long)]
        store_memory: Option<String>,

        /// Agent who executed this action
        #[arg(long)]
        agent: Option<String>,
    },
    
    /// Web Crawl + SenseNova MARS Summarization Pipeline
    SummarizeWeb {
        /// URL to crawl and summarize
        #[arg(short, long)]
        url: String,
    },

    /// Autonomous Mission Agent using SenseNova MARS
    Agent {
        /// The mission for the agent to accomplish
        #[arg(short, long)]
        mission: String,
        
        /// Optional namespace to store the final answer
        #[arg(long)]
        store_memory: Option<String>,
    },

    /// Memory Service Operations (MemBus Native Port)
    Memory {
        #[command(subcommand)]
        action: MemoryAction,
    },
    
    /// Serve the REST API and Dashboard
    Serve {
        #[arg(short, long, default_value_t = 3000)]
        port: u16,
    },
}

#[derive(clap::Subcommand, Debug)]
pub enum MemoryAction {
    /// Store a new memory
    Store {
        #[arg(short, long)]
        namespace: String,
        #[arg(short, long)]
        content: String,
        #[arg(short, long, default_value_t = 0.5)]
        importance: f64,
        #[arg(long)]
        agent: Option<String>,
    },
    /// Query memories
    Query {
        #[arg(short, long)]
        namespace: String,
        #[arg(short, long)]
        query: String,
        #[arg(short, long, default_value_t = 5)]
        top_k: usize,
    },
    /// List memories (Review Section)
    List {
        #[arg(short, long)]
        namespace: String,
        #[arg(short, long, default_value_t = 50)]
        limit: usize,
        #[arg(short, long, default_value_t = 0)]
        offset: usize,
    },
    /// Delete a memory (Manage Section)
    Delete {
        #[arg(short, long)]
        namespace: String,
        #[arg(short, long)]
        id: String,
    },
    /// Trigger decay (forgetting) mechanism
    Decay {
        #[arg(short, long)]
        namespace: String,
    },
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    let result: anyhow::Result<Value> = match cli.command {
        Commands::Video { url, output_dir } => {
            pipeline::video::process_video(&url, &output_dir).await
        }
        Commands::Document { path } => {
            pipeline::document::process_document(&path).await
        }
        Commands::Web { url, store_memory, agent } => match pipeline::web::process_web(&url).await {
            Ok(res) => {
                if let Some(ns) = store_memory {
                    // If store_memory is provided, pipe the compressed text directly into memory
                    let content = res["content_preview"].as_str().unwrap_or("");
                    memory::store(&ns, content, 0.5, agent).await
                } else {
                    Ok(res)
                }
            }
            Err(e) => Err(e),
        },
        Commands::BatchWeb { urls, store_memory, agent } => {
            let url_list: Vec<String> = urls.split(',').map(|s| s.trim().to_string()).collect();
            pipeline::web::process_batch(url_list, store_memory, agent).await
        }
        Commands::SearchHarvest { query, limit, store_memory, agent } => {
            pipeline::search::search_and_harvest(&query, limit, store_memory, agent).await
        }
        Commands::Spider { seed, keyword, max_pages, store_memory, agent } => {
            pipeline::spider::run_spider(&seed, &keyword, max_pages, store_memory, agent).await
        }
        Commands::SummarizeWeb { url } => {
            // 1. Fetch raw text
            match pipeline::web::process_web(&url).await {
                Ok(raw_res) => {
                    let text = raw_res["content_full"].as_str().unwrap_or("");
                    // 2. Summarize via SenseNova MARS
                    match pipeline::llm::summarize_text(text).await {
                        Ok(summary) => {
                            println!("\n=== SENSENOVA MARS SUMMARY ===\n{}\n=======================", summary);
                            Ok(serde_json::json!({
                                "status": "success",
                                "action": "summarized",
                                "summary": summary
                            }))
                        }
                        Err(e) => Err(e)
                    }
                }
                Err(e) => Err(e)
            }
        }
        Commands::Agent { mission, store_memory } => {
            pipeline::agent::run_agent(&mission, store_memory, None).await
        }
        Commands::Memory { action } => {
            match action {
                MemoryAction::Store { namespace, content, importance, agent } => {
                    memory::store(&namespace, &content, importance, agent).await
                }
                MemoryAction::Query { namespace, query, top_k } => {
                    memory::query(&namespace, &query, top_k).await
                }
                MemoryAction::List { namespace, limit, offset } => {
                    memory::list(&namespace, limit, offset).await
                }
                MemoryAction::Delete { namespace, id } => {
                    memory::delete(&namespace, &id).await
                }
                MemoryAction::Decay { namespace } => {
                    memory::decay(&namespace).await
                }
            }
        }
        Commands::Serve { port } => {
            // Placeholder for calling server.rs
            crate::server::run_server(port).await
        }
    };

    match result {
        Ok(data) => exit_with_response(CliResponse::success(data)),
        Err(e) => exit_with_response::<Value>(CliResponse::error(e.to_string())),
    }
}
