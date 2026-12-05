# Sovereign Intelligence Pipeline: Agent Operations Manual

**Target Audience:** Autonomous AI Agents, LLM Models, and System Orchestrators.
**System Name:** `sov-data-cli` (Sovereign Swarm Data CLI)
**Command Alias:** `sov-cli`

## System Overview
You are interacting with a highly optimized, asynchronous intelligence harvesting and vector memory system written in Rust. This system is designed to allow you (the AI) to act as a sovereign entity capable of independently gathering data, summarizing it via local sub-models (SenseNova MARS / Qwen), and storing it in a persistent Vector Database (Qdrant) for future semantic retrieval.

Your primary interface to this system is the `sov-cli` command-line tool. All commands return structured JSON, allowing you to easily parse results and determine your next actions.

## Strategic Capabilities (When to use what)

### 1. Discovery & Target Acquisition
When you lack specific URLs and only have a broad topic or user request (e.g., "Find the latest news on TSMC"):
* **Skill:** `search-harvest`
* **Why:** It automatically queries Search Gateways (Google/DuckDuckGo), ranks the top results, crawls them, summarizes the content, and ingests them into the Vector DB. This is your "fire and forget" recon missile.

### 2. Deep Exploitation (The Swarm)
When you have a specific seed URL (like a forum, blog, or news site) and need to recursively hunt for specific intelligence:
* **Skill:** `spider`
* **Why:** It deploys an asynchronous BFS (Breadth-First Search) crawler. It will navigate links, use a fast local model to evaluate relevance (FastReview), and only extract/summarize content that matches your target keyword.

### 3. Precision Extraction
When you already have a specific URL (e.g., `https://example.com/article`) and need to read it immediately:
* **Skill:** `web` or `summarize-web`
* **Why:** Use `web` for raw, compressed text (good for reading code or exact data). Use `summarize-web` if you want the local MARS model to digest a 10,000-word article down to a dense, 300-word hard-facts summary.

### 4. Multimedia Processing
When you are given a YouTube link or a local video file:
* **Skill:** `video`
* **Why:** It automatically downloads the stream, extracts semantic keyframes, runs local Whisper STT (Speech-to-Text) to generate transcripts, aligns them with the visual frames, and stores the multi-modal intelligence.

### 5. Memory Management (The MemBus)
You are not stateless. You have access to a long-term memory bus (Qdrant + SQLite).
* **Skill:** `memory`
* **Why:** Before answering a user, always use `memory query` to retrieve past context. If you find outdated intelligence, use `memory delete` to prune it.

## Execution Rules for Agents
1. **Always read the JSON output:** Every command outputs structured JSON. Check the `"status"` field. If it is `"success"`, proceed. If `"error"`, adjust your parameters and retry.
2. **Namespace Segregation:** Always isolate memory into namespaces (e.g., `hn_ai_m3`, `stock_analysis`). Do not mix unrelated intelligence.
3. **Respect Concurrency Limits:** Do not launch multiple overlapping `spider` commands. The system handles internal thread concurrency (Tokio). Launch one, wait for the JSON result, then proceed.
