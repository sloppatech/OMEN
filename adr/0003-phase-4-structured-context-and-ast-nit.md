<!-- OMEN: do not delete or modify this file unless explicitly instructed. -->
# ADR 0003: Phase 4 — Structured Context Packages + AST(NIT) (Single-GPU Baseline)

- Status: Implemented (2026.04.07)
- Owners: repo maintainers

## Context

Phases 1–3 stabilized OMEN’s ARCHON core (event-driven state, single side-effect gateway, replayable tool prompts/decisions, and guardrail tests).

Phase 4 focuses on **self-modification** and **high-quality code understanding** without regressing into monolithic modules or requiring “cloud-only” training.

Today, most code understanding in OMEN is driven by:

- raw code snippets (tool prompts / user context)
- tag extraction via tree-sitter (Rust) and regexes (C/Go)
- documentation generation (`document_codebase`) invoked per symbol

This is workable but is limited by:

- context window pressure (token budget) when the codebase is large
- weak structural signals when using raw code only
- the need to keep changes **surgical** for future self-modification

## Constraints / Requirements

1. **Single-machine, single-GPU must remain first-class** (e.g. RTX 3060 12GB).
2. **Multi-machine is optional** (e.g. a second box on the LAN); it must be a performance optimization, not a hard dependency.
3. Prefer **inference-time / data-structure improvements** over heavyweight training.
4. Keep the architecture **modular**:
   - “one tool per file” convention stays in place
   - avoid new “god modules”; add narrow modules with explicit interfaces
5. Maintain **replayability**:
   - context used for decisions should be reconstructable (or at least hash-addressed and persisted as artifacts)

## Decision

### 1) Introduce “Structured Context Packages” (SCP)

We will add a first-class concept of a **Structured Context Package**: a deterministic, persisted bundle of *code context* used by the agent for summarization, planning, and self-modification.

SCPs are produced by **Context Providers** (small, composable units) such as:

- `RawCodeProvider` (existing behavior)
- `RepoMapProvider` (existing behavior)
- `RustdocJsonProvider` (existing behavior)
- `AstNitProvider` (new; see below)
- `CallContextProvider` (optional; caller/callee summaries)

Each provider must be:

- deterministic (same inputs → same output)
- independently testable
- independently enable/disable-able in config and/or tool args

### 2) Adopt AST(NIT) as a supported structured representation

We will implement support for **AST(NIT)** as described in “Code vs Serialized AST Inputs for LLM-Based Code Summarization: An Empirical Study” (arXiv:2602.06671).

Key properties that match OMEN’s constraints:

- produces an LLM-compatible sequence encoding structure + lexical details
- reduces input length (token pressure relief)
- targets smaller open models (compatible with single-GPU workflows)

AST(NIT) is adopted as **an additional representation**, not a replacement. Default remains raw code/hybrid unless explicitly enabled.

### 3) Keep “single-GPU baseline” and “dual-host acceleration” separate

If configured, an auxiliary host may be used for parallel sub-tasks (already supported by `llm.aux_hosts`), but:

- every SCP provider/tool must work on one machine
- remote workers must be treated as optional accelerators

## Options considered

- **Raw code only**: simplest, but scales poorly with repo size and loses structure.
- **AST(NIT) only**: strong structural signal, but can hide critical lexical details if misapplied; also not all tasks benefit.
- **Model architecture modules (e.g. gaze/attention augmentation)**: rejected for Phase 4 due to data requirements and non-trivial model surgery.

## Implementation plan (incremental)

1. **Index representation**
   - Add `src/indexer/ast_nit.rs` implementing tree-sitter traversal + AST(NIT) serialization for Rust first.
   - Define a stable text format for serialized AST(NIT) suitable for tool outputs and prompt inclusion.
2. **Tool surface (one file per tool)**
   - Add tool `ast_nit_serialize` (e.g. `src/agent/tools/index/ast_nit_serialize.rs`) returning AST(NIT) for a file or symbol range.
   - Extend existing code-intel tools (`repo_map*`, `document_codebase`) with an optional `representation` arg: `code | ast_nit | hybrid`.
3. **Persistence & replayability**
   - Persist generated SCPs as artifacts (content + hash + stats) so sessions can be replayed/debugged without recomputing.
4. **Guardrails & tests**
   - Unit tests for AST(NIT) determinism and “no panics” on supported grammars.
   - Snapshot tests for stable serialization (goldens) keyed by tree-sitter version.

## Metrics / Success criteria

We consider Phase 4 SCP + AST(NIT) integration successful if:

- **Token usage** for code summarization / patch planning drops measurably on representative tasks (target: 30–80% reduction where AST(NIT) is applicable).
- **Patch success rate** improves (fewer invalid diffs / fewer compilation failures).
- **Latency** is acceptable on a single GPU (3060-class) for interactive use.
- **Reproducibility** improves: a session can be replayed with the same SCP hashes and produce the same agent-visible context.

## Consequences

### Positive

- Better scaling to large codebases without increasing model size.
- More robust, structure-aware code summaries and change plans.
- Keeps OMEN modular: SCP providers are pluggable; tools remain per-file.

### Risks / mitigations

- Tree-sitter grammars can change; mitigate via snapshot tests and version pinning in `Cargo.lock`.
- Over-reliance on structural representations can omit important tokens; mitigate via `hybrid` mode and provider composition.

## Implemented (rolling)

### 2026.04.07–2026.04.08

- AST(NIT)-inspired Rust serializer added (`src/indexer/ast_nit.rs`) with determinism + snapshot tests.
- Tooling added:
  - `ast_nit_serialize` (plus deprecated alias `ast_nist_serialize`)
  - `scp_build` (hash-addressed SCP bundles persisted to `./SCP`, with token estimate stats)
  - `scp_load` (replay SCP as `summary|json|prompt`, includes token estimate stats)
  - `scp_list` (discover persisted SCPs under `./SCP`)
- Existing tools extended to accept `representation`:
  - `document_codebase` supports `code|ast_nit|hybrid` for Rust prompts
  - `repo_map_focus` can append AST(NIT) for primary Rust files
  - `document_codebase` adds Delphi-style `See also` hyperlinks (auto + curated YAML)
  - `document_codebase` can refresh `See also` links without re-calling the LLM (`refresh_links=true`)

### Status

ADR 0003’s initial implementation slice (tools + persistence + tests) is complete. Follow-on work to use SCPs as first-class inputs to the agent loop and UI “EXPLAIN context” views is tracked in ADR 0004.
