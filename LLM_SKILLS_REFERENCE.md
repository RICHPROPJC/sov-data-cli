# Sovereign Intelligence Pipeline: Skills Reference

**Target Audience:** Autonomous AI Agents, LLM Models
**Command Alias:** `sov-cli`

This reference defines the exact syntax for executing skills via the CLI. All operations must be run in the terminal.

---

## 1. Web Extraction (`web`)
Extracts clean, compressed text from a given URL without summarizing it.
**Usage:**
```bash
sov-cli web --url <URL> [--store-memory <NAMESPACE>]
```
**Returns (JSON):**
`{"status": "success", "action": "web_compressed", "url": "...", "content_full": "..."}`

## 2. Web Summarization (`summarize-web`)
Crawls a URL and passes the raw text to the local MARS model to generate a dense, hard-facts summary.
**Usage:**
```bash
sov-cli summarize-web --url <URL>
```
**Returns (JSON):**
`{"status": "success", "action": "summarized", "summary": "..."}`

## 3. Search Engine Harvest (`search-harvest`)
Queries the internal Search Gateway, retrieves top links, automatically crawls, summarizes, and stores the results.
**Usage:**
```bash
sov-cli search-harvest --query "<QUERY>" --limit <N> --store-memory <NAMESPACE>
```
**Returns (JSON):**
`{"status": "success", "action": "harvested", "results": [...]}`

## 4. Spider Swarm (`spider`)
Deploys asynchronous BFS crawler to follow links from a seed URL, filtering by keyword via FastReview, and storing matching intelligence.
**Usage:**
```bash
sov-cli spider --seed <URL> --keyword "<KEYWORD>" --max-pages <N> --store-memory <NAMESPACE>
```
**Returns (JSON):**
`{"status": "success", "action": "spider_completed", "pages_crawled": N, "matches_found": N}`

## 5. Video Processing (`video`)
Downloads a video, extracts frames, runs Whisper STT, and vectorizes the transcript.
**Usage:**
```bash
sov-cli video --url <URL> --output-dir <PATH>
```
**Returns (JSON):**
`{"status": "success", "action": "video_processed", "video_id": "...", "transcript_length": N}`

## 6. Memory Management (`memory`)
Direct access to the Qdrant Vector DB + SQLite Metadata store.

### Store Memory
```bash
sov-cli memory store --namespace <NAMESPACE> --content "<CONTENT>" --importance <0.0-1.0>
```

### Query Memory (Semantic Search)
```bash
sov-cli memory query --namespace <NAMESPACE> --query "<QUERY>" --top-k <N>
```
**Returns (JSON):**
`{"status": "success", "results": [{"id": "...", "content": "...", "rank": N}]}`

### List Memories
```bash
sov-cli memory list --namespace <NAMESPACE> --limit <N> --offset <N>
```

### Delete Memory
```bash
sov-cli memory delete --namespace <NAMESPACE> --id <MEMORY_ID>
```

## 7. Autonomous Agent (`agent`)
Delegates a high-level mission to the internal MARS agent, allowing it to internally orchestrate search, crawl, and reasoning loops.
**Usage:**
```bash
sov-cli agent --mission "<MISSION_DESCRIPTION>" [--store-memory <NAMESPACE>]
```
**Returns (JSON):**
`{"status": "success", "action": "mission_accomplished", "answer": "..."}`
