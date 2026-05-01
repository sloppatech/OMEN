<!-- OMEN: do not delete or modify this file unless explicitly instructed. -->
# ADR AUX 0001: Ingest External Docs (FPC/Lazarus) into Docs DB + Vector DB

- Status: Implemented (2026.04.08)
- Owners: repo maintainers
- Related:
  - ADR 0001 (Sovereign core)
  - ADR 0002 (Guardrails + ToolRegistry decomposition)
  - ADR 0004 (Graph memory + context pipeline)

## Context

OMEN already supports “structured docs” for Rust via `docs_ingest_rustdoc_json`:

- stores docs in the docs database (SQLite/Postgres) for keyword/FTS search (`docs_search`)
- optionally embeds docs into Qdrant for semantic retrieval (`docs_semantic_search`)

For non-Rust ecosystems (specifically FPC/Lazarus), there is no rustdoc JSON equivalent.
However, the docs exist as extracted HTML (or Markdown/TXT), and we want:

- **hybrid retrieval** (fast keyword search + semantic search)
- **inventory visibility** (list what’s ingested and under what label)
- **repeatable ingestion** (re-run without duplicating vectors unpredictably)

## Decision

Introduce a general “directory/file docs ingestion” path for external documentation (starting with FPC/Lazarus):

1) **Docs DB ingestion**
- Recursively ingest a directory (or single file) of docs.
- Convert HTML → text using an HTML-to-text renderer.
- Chunk content using `config.docs.chunk_chars`.
- Upsert each chunk as a docs DB item keyed by `(crate_label, path#chunk=N)` so ingestion is idempotent.

2) **Vector DB ingestion (optional)**
- If `vectordb.enabled=true` and `docs.embed_to_vectordb=true`, and ingestion is invoked with `embed=true`,
  embed each chunk into Qdrant using `config.docs.vectordb_collection`.
- Each embedded chunk includes a **stable payload `id`** derived from scope + crate_label + path + chunk index.
- Qdrant point IDs use a **deterministic UUID** derived from `payload.id` (fallback to text), so upserts are
  idempotent and use a Qdrant-valid point ID format (UUID or integer).

**Performance / throughput (future)**
- Current ingestion can be CPU-heavy during HTML → text + chunking; embedding/upsert is typically sequential.
- Improve GPU utilization by introducing **bounded concurrency** for embedding/upsert (N in-flight chunks) with
  backpressure and a small error threshold to avoid long silent failures when the embed model is unavailable.
- Make concurrency configurable (default small, e.g. 2–8) and surface throughput metrics (chunks/sec) in the TUI.

3) **Interfaces**
- Provide an agent tool: `docs_ingest_directory` (subject to OMEN tool security rules, including `restrict_to_cwd`).
- Provide a CLI subcommand: `omen docs ingest-directory` for ingesting docs without starting the TUI.
- Do **not** add ecosystem-specific flags like `--lazarus` / `--fpc`; ingestion stays agnostic. Use a generic
  `--crate <label>` (e.g. `--crate lazarus`, `--crate fpc`, `--crate lcl`) to namespace doc corpora.

4) **Retrieval ergonomics**
- Extend `docs_semantic_search` with an optional `crate` filter so users can target `fpc`, `lazarus`, etc.

## Consequences

- External docs can be searched via `docs_search` (keyword) and `docs_semantic_search` (semantic).
- Ingestion is repeatable and updates existing rows/vectors rather than creating uncontrolled duplicates.
- Users must provide extracted docs (e.g. HTML files); ingesting CHM/FPDoc XML directly is out of scope here.
- Embedding large docsets can be slow and depends on LM Studio + Qdrant availability/configuration.
- Embedding throughput can be improved later via controlled parallelism; correctness is independent of ordering.

## Implemented (2026.04.08)

All six docs tools are live under `src/agent/tools/docs/`:

| Tool | File | Purpose |
|---|---|---|
| `docs_ingest_directory` | `docs_ingest_directory.rs` | Recursively ingest HTML/TXT docs into docs DB + optional vector embed |
| `docs_search` | `docs_search.rs` | Keyword / FTS search over ingested docs |
| `docs_semantic_search` | `docs_semantic_search.rs` | Semantic (embedding) search via Qdrant, optional `crate` filter |
| `docs_list_ingested` | `docs_list_ingested.rs` | List ingested crate labels and chunk counts |
| `docs_ingest_rustdoc_json` | `docs_ingest_rustdoc_json.rs` | Ingest Rust `rustdoc --output-format json` for first-class Rust docs |
| `document_codebase` | `document_codebase.rs` | Generate structured docs for in-repo symbols (extended from ADR 0003) |

Ingestion is idempotent (upsert by `(crate_label, path#chunk=N)`). Vector upserts use deterministic UUIDs derived from payload ID so re-ingestion does not duplicate Qdrant points.
