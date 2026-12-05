#!/usr/bin/env python3
"""
sov_data_mcp_server.py
FastMCP wrapper for a locally installed `sov-data-cli`.

Env:
  SOV_DATA_CLI_PATH  absolute path to sov-data-cli (optional; PATH lookup otherwise)
"""

from __future__ import annotations

import os
import shutil
import subprocess

from mcp.server.fastmcp import FastMCP

mcp = FastMCP("sov-data-cli")


def get_cli_path() -> str:
    env = os.environ.get("SOV_DATA_CLI_PATH")
    if env:
        return env
    found = shutil.which("sov-data-cli")
    if found:
        return found
    raise RuntimeError(
        "sov-data-cli not found. Put it on PATH or set SOV_DATA_CLI_PATH."
    )


def run_sov_data(args: list) -> str:
    cmd = [get_cli_path()] + args
    try:
        res = subprocess.run(cmd, capture_output=True, text=True, check=True)
        return res.stdout if res.stdout else "Success: No output returned."
    except subprocess.CalledProcessError as e:
        return f"Error executing sov-data-cli: {e.stderr}"
    except RuntimeError as e:
        return str(e)


@mcp.tool()
def process_video(video_path: str) -> str:
    """Process a video file or URL (keyframes / STT / embed pipeline)."""
    return run_sov_data(["video", "--url", video_path, "--output-dir", "/tmp"])


@mcp.tool()
def process_document(doc_path: str) -> str:
    """Process a document (parse -> chunk -> embed)."""
    return run_sov_data(["document", "--path", doc_path])


@mcp.tool()
def crawl_web(url: str) -> str:
    """Crawl one URL to markdown/text."""
    return run_sov_data(["web", "--url", url])


@mcp.tool()
def spider_web(seed_url: str, keyword: str, depth: int = 20) -> str:
    """BFS spider from seed_url filtered by keyword."""
    return run_sov_data(
        ["spider", "--seed", seed_url, "--keyword", keyword, "--max-pages", str(depth)]
    )


@mcp.tool()
def summarize_web(url: str) -> str:
    """Crawl + summarize a webpage."""
    return run_sov_data(["summarize-web", "--url", url])


@mcp.tool()
def memory_ops(action: str, namespace: str = "default", content_or_query: str = "") -> str:
    """Memory store/query/list/delete/decay."""
    args = ["memory", action]
    if action == "store":
        args.extend(["--namespace", namespace, "--content", content_or_query])
    elif action == "query":
        args.extend(["--namespace", namespace, "--query", content_or_query])
    return run_sov_data(args)


@mcp.tool()
def session_summarize(file: str, namespace: str = "claude-code") -> str:
    """Summarize an agent session JSONL into memory."""
    return run_sov_data(["memory", "summarize", file, "--namespace", namespace])


@mcp.tool()
def search_harvest(query: str) -> str:
    """Search + crawl top results."""
    return run_sov_data(["search-harvest", "--query", query])


@mcp.tool()
def batch_crawl_web(urls: str) -> str:
    """Concurrent crawl of comma-separated URLs."""
    return run_sov_data(["batch-web", "--urls", urls])


@mcp.tool()
def data_agent_mission(mission: str) -> str:
    """Run a data-agent mission string."""
    return run_sov_data(["agent", "--mission", mission])


if __name__ == "__main__":
    mcp.run()
