> **Team tree:** this standalone snapshot is also nested under [`RICHPROPJC/sov-cli`](https://github.com/RICHPROPJC/sov-cli) as `sov-data-cli/` (commit `f611505` on 2026-12-05). Prefer the monorepo for how `sov-cli` and `sov-data-cli` run together — see `docs/TEAM_RUNTIME.md` there. This repo is kept as a mirror; it was not deleted.

# sov-data-cli

Personal snapshot of a Rust **data** CLI (`sov-data-cli` **0.1.0**) used alongside `sov-cli` in Chau's local stack: video / document / web crawl / spider / search-harvest / memory / MCP / dashboard UI source.

This is a working local tool dump, **not** a marketed product. Paths and model seats on the original machine change often; configure everything for **your** localhost.

## Build

```bash
git clone https://github.com/RICHPROPJC/sov-data-cli.git
cd sov-data-cli
cargo build --release
cargo install --path . --force
```

## Commands (high level)

`video`, `document`, `web`, `batch-web`, `search-harvest`, `spider`, `summarize-web`, `agent`, `memory`, `serve`, `mcp` — see `src/` / `--help` for the live clap surface.

## Config / env

Do **not** expect Chau's disk layout. Useful env vars:

- `SOV_SEARCH_URL` — search gateway / SearXNG base (default `http://127.0.0.1:8889`)
- `SOV_QDRANT_URL` — default `http://127.0.0.1:6334`
- `SOV_WHISPER_MODEL` — path to a Whisper ggml model file (default `models/ggml-base.bin`)
- `SOV_SUMMARIZE_URL` / `SOV_SUMMARIZE_MODEL`, `SOV_REVIEW_URL` / `SOV_REVIEW_MODEL`, `SOV_MARS_URL`
- `QWEN_RERANK_URL` / `QWEN_RERANK_MODEL`
- `SOV_DATA_CLI_PATH` — for `sov_data_mcp_server.py`

Dashboard UI source lives under `ui/` (Vite). Build it yourself:

```bash
cd ui
npm install
npm run build
```

`serve` can expose a local dashboard (historically port `3002` on the author machine). Bind to whatever you configure; nothing here should require a Tailscale IP.

## MCP wrapper

```bash
pip install mcp
python sov_data_mcp_server.py
```

Runs the `sov-data-cli` binary from `PATH` / `SOV_DATA_CLI_PATH` only — no SSH wrappers.

## Excluded from this publish

- `data/`, embedding caches, onnxruntime tarballs
- `ui/node_modules`, prebuilt `ui/dist`
- Personal `deploy.sh` / `sync_*.sh` / docker wrappers that mounted `a personal home directory` and used password-based SSH
- Release binaries and `target/`

## Honesty note

Routes for summarization / memory / search assume **you** run compatible local services. If doctor-style checks fail, fix config — do not assume the author's seats.
