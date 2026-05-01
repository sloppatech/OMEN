<!-- OMEN: do not delete or modify this file unless explicitly instructed. -->
# ADR 0004: Phase 4 — Deterministic Graph Memory + Context Pipeline (Single-GPU First)

- Status: Implemented (2026.04.08)
- Owners: repo maintainers
- Related:
  - ADR 0001 (Sovereign core)
  - ADR 0002 (Guardrails + ToolRegistry decomposition)
  - ADR 0003 (Structured Context Packages + AST(NIT))

## Context

Phase 4 is about scaling OMEN’s **code understanding** and **self-modification safety** on constrained hardware:

- must run well on a **single machine / single GPU** (e.g. RTX 3060 12GB)
- may optionally use a second machine on a LAN as an accelerator (already supported via `llm.aux_hosts`), but it must not be required

OMEN’s ARCHON core already provides:

- replayable domain facts for tool prompting/decisions
- a single side-effect gateway (`CommandBus`)
- modular tool implementation (“one tool per file”)

However, “read files + prompt the LLM” does not scale well to real repos:

- context windows saturate quickly
- retrieval noise harms answer quality
- agents waste tool calls exploring rather than reasoning
- patches can regress because impact/test scope is guessed

Recent research relevant to **local / on-device** agent systems converges on the same engineering direction:

- build a **deterministic, AST-derived code graph memory** (Tree-sitter → graph) and query it before reading raw code
- compress/prune context for **repair sufficiency**, not maximal compression
- separate tool use into **tool selection** vs **argument generation**
- do cheap **graph-based impact analysis** before editing and testing
- treat agent workloads as phaseful (prefill, decode, resume) for better serving/scheduling

See: AgentServe (arXiv:2603.10342), Codebase-Memory (arXiv:2603.27277), Compressing Code Context… (arXiv:2603.28119), DualTune (arXiv:2510.00229), SpIDER (arXiv:2512.16956), Memory for Autonomous LLM Agents (arXiv:2603.07670), TDAD (arXiv:2603.17973).

## Decision

We will implement a Phase 4 “**Graph Memory → Context Pipeline**” where deterministic preprocessing becomes first-class and inspectable.

### 1) Deterministic Code Graph Memory (“GraphStore”)

Introduce a persisted, deterministic code graph derived from parsing and indexing:

- nodes: files, modules, symbols (fn/struct/enum/trait/impl), tests
- edges: contains, imports/uses, calls (best-effort), implements, references (best-effort)
- metadata: language, span (line ranges), signature, cache key, timestamps

**Determinism:** the same codebase state produces the same graph content (up to known parser version drift).

**Backend:** implement **dual-backend** persistence aligned with `StorageBackend`:

- SQLite: default single-machine path (low friction)
- Postgres: higher scale / shared DB path

GraphStore is a data layer, not “LLM-extracted knowledge”: it must never silently skip files due to model errors.

### 2) Context Pipeline that outputs SCPs (ADR 0003)

Adopt an explicit pipeline that produces **Structured Context Packages (SCPs)** for each agent turn:

1. **Query planning**: decide which providers to use and budgets (tokens/lines/items).
2. **Retrieval**: graph queries + text search + embedding retrieval (optional), each producing candidates.
3. **Gating**: drop low-quality/low-relevance candidates (including “refuse to inject”).
4. **Pruning/compression**: reduce candidates to “repair-sufficient” context.
5. **Assembly**: output an SCP artifact with:
   - content blocks
   - hashes
   - stats (token estimates, truncation, provider contributions)
   - an explain trace (“why included”)

The pipeline must be:

- deterministic given fixed inputs (graph snapshot + config + query)
- inspectable (EXPLAIN output and metrics)
- composable (providers are independent, enable/disable-able)

### 3) Tool orchestration: separate selection from arguments

Add a two-stage tool-orchestration design:

- **Tool Router**: chooses tool(s) and a high-level plan (may be heuristic first, then optional small-model).
- **Tool Argument Emitter**: produces structured args for the selected tool(s) (LLM-assisted, schema validated).

This keeps local models from failing the whole tool call due to weak selection, and aligns with ARCHON’s goal of auditable intent.

### 4) Graph-based impact analysis and test targeting

Before applying patches (and before choosing validation scope), compute an **impact set** using graph expansion:

- start set: files/symbols being edited
- expand: callers/callees, impl/trait relations, module boundaries, import adjacency, test adjacency

Use the impact set to:

- choose which files to include in the SCP
- propose which tests/build checks to run (and why)
- reduce regressions from “small change, big break”

### 5) Phase-aware scheduling (single GPU; optional aux host)

Track agent workload phases explicitly in domain/system events:

- prompt build / prefill
- decode
- tool execution wait
- resume after tool

Use this to:

- prioritize latency-sensitive work on the main GPU
- push parallelizable subtasks (summaries, doc generation, indexing) to `llm.aux_hosts` when configured

This does not require changing the model server; it is OMEN-side orchestration.

## Non-goals (this phase)

- Training new base models
- Requiring multi-host or datacenter infra
- Replacing raw code context entirely (hybrid remains supported via ADR 0003)

## Implementation plan (incremental, decision-complete)

### Step A — GraphStore schema + adapters

1. Define a backend-agnostic `GraphStore` trait (CRUD + queries needed by pipeline):
   - upsert file
   - upsert symbols
   - upsert edges
   - query by symbol/file
   - expand impact set (bounded BFS with parameters)
2. Implement `SqliteGraphStore` (new tables in the existing SQLite DB file).
3. Implement `PostgresGraphStore` (new tables alongside existing `codebase_index` tables).
4. Ensure both backends share semantics and stable query ordering.

### Step B — Deterministic graph extraction (Rust first)

1. Rust: use tree-sitter-rust to extract:
   - file-level module structure
   - symbol defs + spans + signatures (reuse/extend existing tag extraction)
   - “best effort” call edges where feasible; otherwise leave as future enhancement
2. Keep graph extraction deterministic and bounded (no LLM involvement).
3. Add version stamps (tree-sitter + grammar version) into graph metadata for traceability.

### Step C — Context pipeline producing SCP + EXPLAIN

1. Implement a `ContextPlanner` that takes:
   - user query + current focus
   - graph snapshot id/hash
   - budgets (max tokens, max files, max symbols)
2. Implement providers:
   - Graph query provider (symbols + spans + neighbors)
   - Repo map provider (existing)
   - Optional embedding retrieval provider (existing vector DB, if enabled)
3. Implement gating + pruning:
   - hard cap by budgets
   - keep “repair ingredients” for code edits: definition + signature + key call sites + relevant tests
4. Persist SCP artifact and attach its hash to events for replay/debug.
5. Add an “EXPLAIN context” view in UI later; for now emit a tool output and/or health log entry.

### Step D — Tool Router stage (heuristic first)

1. Start with deterministic heuristics:
   - if query contains “index/search/symbol”: route to index/search tools
   - if query contains “edit/patch/bugfix”: route to patch planning + impact analysis
2. Add optional small-model router later (on-device), keeping the interface stable.

### Step E — Impact analysis and validation targeting

1. Implement `impact_expand` query in GraphStore.
2. Add a tool that outputs:
   - impacted files/symbols
   - why each was included (edge explanation)
   - recommended validations (unit tests/build steps) based on impacted set

## Metrics / Success criteria

Measured on representative repo tasks (code Q&A, localization, small patches):

- token usage reduction for context assembly (target: 30%+ for non-trivial tasks)
- fewer “exploration” tool calls (target: 2× reduction for repo navigation tasks)
- higher patch success rate (build/test passes, fewer follow-up fixes)
- deterministic reproducibility (same repo snapshot + query → same SCP hash and explain)
- acceptable latency on single GPU for interactive use

## Consequences

- More code and more tables, but lower runtime cost and higher reliability.
- Makes self-modification safer by grounding decisions in deterministic structure.
- Reinforces non-monolithic architecture by forcing narrow, testable providers and stores.

## Implemented (rolling)

### 2026.04.08 — GraphStore + indexing + deterministic planners (initial slice)

- GraphStore module added with dual backends:
  - SQLite graph tables stored in the same `omen.db` as sessions/messages.
  - Postgres graph tables stored in the configured schema.
- Tools added:
  - `graph_index` — deterministic graph indexing (Rust + C + Go symbols; Rust best-effort edges).
  - `scp_plan` — deterministic SCP file planning from GraphStore (optional auto-build via `scp_build`).
  - `impact_analyze` — bounded BFS impact expansion with explainable reason paths.
- GraphStore metadata: `graph_meta` table + `GraphStore::{set_meta,get_meta}` used by indexers to store version stamps and indexing parameters.

### 2026.04.08 — Context pipeline injection (opt-in)

- Added an opt-in context pipeline that builds + injects an SCP prompt at the start of each user turn (pre-LLM call), driven by GraphStore planning.
- Config: `context_pipeline.enabled` + `context_pipeline.*` (representation, max_files, output_dir, explain).
- Emitted `SystemEvent::StructuredContextInjected` (hash + file_count + representation) for auditability and UI observability (Health overlay).
- Health overlay now surfaces both the **current** LLM phase (`SystemEvent::LlmPhaseChanged`) and the **latest** injected SCP (hash + counts).
- `context_explain` is session-scoped: the context pipeline persists a per-session “last SCP” pointer + `{hash}.plan.json` so the explain output does not race across sessions.
- Step C provider composition (initial): the context pipeline can attach deterministic **supplement blocks** (repo map + optional semantic memory/docs hits) into the SCP artifact so non-file context is replayable and hash-addressed.
- SCP supplements are included in the per-session plan artifact and shown by `context_explain` for auditing.
- Supplement blocks are gated with injection scanning; suspicious blocks are dropped instead of injected.
- Optional: include `impact_analyze` output as a supplement for edit/patch-like queries.
- For edit/patch-like queries, the file plan is expanded via `GraphStore::impact_expand` so impacted neighbors can be included in the SCP file list (bounded + deterministic).
- Optional: include Postgres BM25 chunk search hits (`codebase_search` mode=text) as additional file-plan candidates.
- Context budgets (initial): the pipeline can auto-tune `scp_build.max_file_chars` from a max total tokens estimate to keep SCPs bounded deterministically.
- Line-range slicing (initial): when `context_pipeline.use_line_ranges=true`, the pipeline passes per-file `file_ranges` into `scp_build` based on GraphStore symbol spans (+ optional header lines), so SCPs can be “repair-sufficient” without whole-file truncation.
- SCP inventory (initial): SCP artifacts and the session’s “last injected SCP” pointer are persisted in the storage DB (`scp_artifacts`, `session_last_scp`), and `scp_list` / `context_explain` prefer DB lookup over filesystem scanning.

### 2026.04.08 — Test adjacency + targeted validation (initial)

- `graph_index` now extracts Rust `#[test]` / `#[tokio::test]` functions as `kind="test"` symbols (best-effort).
- `impact_analyze` now suggests targeted `cargo test <name>` commands when such test symbols are reachable from the impacted set.
- `GraphStore::impact_expand` added as the backend-agnostic API for deterministic, bounded impact expansion (tool uses it).

### 2026.04.08 — Tool Router + Argument Emitter (initial)

- Added a deterministic Tool Router that can apply a per-turn allowlist of tools for narrow intents (docs, indexing/SCP/graph, edit/patch tasks).
- Added a bounded “argument emitter” repair pass: when the LLM proposes a tool call with invalid/incomplete JSON arguments, OMEN validates against the tool’s JSON schema and can run a follow-up LLM call to emit schema-conformant arguments before prompting the user/executing.
- Observability: emits `SystemEvent::ToolRouterActivated` (intent + tool_count) and `SystemEvent::ToolArgsRepaired` (repaired_count).
