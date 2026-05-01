# Agent Architecture — Raiding Targets

These are OPEN SOURCE project from which good code can be taken.
This way we don't have to reinvent the wheel every time when 
generating new code. And can save context.

## Snippet Library

| Target | What to Raid |
|---|---|
| [`simonw/llm`](https://github.com/simonw/llm) | Plugin architecture for snippet and embedding workflows |
| [`continuedev/continue`](https://github.com/continuedev/continue) | `@codebase` indexing logic for embedding and retrieval |
| [`Aider-AI/aider`](https://github.com/Aider-AI/aider) | Repo-map approach for code structure without full context load |

## Context / Memory

| Target | What to Raid |
|---|---|
| [`mem0ai/mem0`](https://github.com/mem0ai/mem0) | Layered memory architecture (working / episodic / factual) |
| [`microsoft/graphrag`](https://github.com/microsoft/graphrag) | Entity extraction for building "what does the agent know about X" graphs |
| [`cpacker/MemGPT`](https://github.com/cpacker/MemGPT) | Context paging and eviction logic |

## Web Search

| Target | What to Raid |
|---|---|
| [`assafelovic/gpt-researcher`](https://github.com/assafelovic/gpt-researcher) | Search orchestration loop |
| [`jina-ai/reader`](https://github.com/jina-ai/reader) | URL-to-clean-markdown conversion (the `r.jina.ai/` trick) |

## Rust Documentation Retrieval

| Target | What to Raid |
|---|---|
| `rustdoc --output-format json` | Structured JSON of all public API items per crate — primary indexing source |
| [`rust-analyzer`](https://github.com/rust-lang/rust-analyzer) (LSP) | Hover/completion data for in-project symbol lookups |
| [`docs.rs` public API](https://docs.rs/about/metadata) | Pre-built rustdoc JSON for every published crate, fetchable on demand |
| [`dtolnay/prettyplease`](https://github.com/dtolnay/prettyplease) | Snippet formatting before storage |
| Rust Reference E-codes | One-time scrape; index by error code for compiler error → pattern lookup |

## Supporting Libraries (what was actually chosen)

| Library | Role | Status |
|---|---|---|
| `Qdrant` | Vector store (server-based, used in production) | **Used** |
| `nomic-embed-text` via LM Studio | Local embeddings (LM Studio serves the embedding model) | **Used** |
| `SearXNG` | Self-hosted search aggregator (no API keys) | **Used** |
| `LanceDB` | Embedded vector store (no server, Arrow-native) — early candidate | **Not used** (Qdrant chosen) |
| `ChromaDB` | Alternative vector store — early candidate | **Not used** (Qdrant chosen) |
| `trafilatura` | Article extraction / HTML boilerplate stripping — early candidate | **Not used** (Jina Reader used instead) |
