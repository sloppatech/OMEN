# OMEN — Code Sources & Attribution

This document records **non-crate** external sources that shaped OMEN:

- **Repositories** we ported code from, studied, or “raided” for specific patterns (and *why*).
- **Research papers / docs** we considered or implemented ideas from (and *why / why not*).

Rust crate dependencies are intentionally **not** repeated here (they already live in `Cargo.toml` / `Cargo.lock`).

---

## Summary: What We Used (and Why)

### Repositories

| Source | How it was used | Why it was used | Where it shows up in OMEN |
|---|---|---|---|
| **Aider** | Direct code ports (RepoMap + SEARCH/REPLACE edit application) | Proven “coding agent ergonomics” primitives: good repo ranking and robust patch application under file drift | `src/indexer/repomap.rs`, `src/agent/search_replace.rs`, `src/agent/tools/fs/search_replace.rs` |
| **Schreibmaschine** *(private, uses self-made [micro](https://micro-editor.github.io) rust port)* | Direct adaptation (editor core) | Reuse a working multi-cursor editor with Unicode/grapheme correctness | `src/editor_core.rs` |
| **GPT Researcher** | Direct adaptation (research orchestration loop) | Known-good web research pipeline shape (query expansion → source read → per-source summary → synthesis) | `src/agent/tools/research/deep_research.rs` |
| **Mem0** | Architectural inspiration (memory tiers + searchable store) | Simple, composable mental model for long-term memory that fits local-first constraints | `src/memory/mod.rs`, `src/storage/postgres.rs` |
| **MemGPT / Letta** | Pattern inspiration (session paging/eviction summary slot) | Gives the system a place to store a compact “conversation summary” when contexts get long | `src/storage/sqlite.rs`, `src/storage/postgres.rs` |
| **Jina Reader** | Integration pattern (`r.jina.ai` URL rewriting) | Cheap, pragmatic way to get LLM-friendly article text without building a full scraper/boilerplate remover | `src/agent/tools/web/read_url.rs` |
| **Codex CLI / Claude Code / Continue / Qwen Code / TermIDE** | Studied (design patterns) | Compare agent loop / safety / context plumbing / TUI structure without copying code | “Studied repositories” section below |

### Research / Papers / Docs

| Source | Status in OMEN | Why it mattered | Where it shows up |
|---|---|---|---|
| **Circular Reasoning: Understanding Self-Reinforcing Loops in Large Reasoning Models** (arXiv:2601.05693v1) | Implemented (loop guards) | Concrete motivation for explicit loop-breakers instead of silent retries | `src/agent/session.rs` |
| **A Functional Software Reference Architecture for LLM-Integrated Systems** (Bucaioni et al., 2025) | Considered / informs ARCHON | Anchors ARCHON as a “software architecture” problem, not just prompt engineering | `ARCHON_PAPER.md`, ADRs |
| **Codebase-Memory** (arXiv:2603.27277v1) | Partially implemented direction | Reinforced the choice of **deterministic** (tree-sitter) indexing + graph querying over LLM-extracted graphs | `src/agent/tools/index/graph_index.rs`, `src/graphstore/*` |
| **TDAD: Test-Driven Agentic Development** (arXiv:2603.17973v2) | Partially implemented direction | Motivated graph-based impact expansion (“what might break if I change X?”) | `src/agent/tools/index/impact_analyze.rs` |
| **Function Calling** (Mistral docs) | Implemented (tool schema conventions) | Practical reference for tool JSON schemas and local-LLM compatibility expectations | Tool schemas across `src/agent/tools/**` |

More “Phase 4” candidate papers considered (not fully implemented yet) are listed in `research/DEEPRESEARCH_CHATGPT.md` and `research/PHASE_4_RESEARCH.md`.

---

## 1. Direct Code Ports and Adaptations

These are OMEN files or functions that are directly ported, adapted, or translated from an external project's source code.

---

### [Aider](https://github.com/Aider-AI/aider) — RepoMap: PageRank algorithm

| | |
|---|---|
| **Source file** | `aider/repomap.py` |
| **OMEN file** | `src/indexer/repomap.rs` (core algorithm + weighting) |

OMEN’s repo map uses the same overall approach as Aider: build a weighted file graph, run PageRank, then map scores back to symbols/tags. OMEN adapts this for its own indexing/storage model (tags come from OMEN’s code symbol index database, not from Aider’s runtime).

What was taken / mirrored conceptually:

- **Graph construction** (`RepoMap::build_graph`) — weighted edges from reference sites to definition sites.
- **PageRank** (`RepoMap::pagerank`) — damping factor (0.85), iterative scoring, plus personalization bias for “chat files”.
- **Tag scoring** (`RepoMap::rank_tags`) — propagate file ranks back into tag ordering for rendering.

---

### [Aider](https://github.com/Aider-AI/aider) — Search/Replace engine

| | |
|---|---|
| **Source file** | `aider/coders/search_replace.py` |
| **OMEN file** | `src/agent/search_replace.rs` (core algorithm) + `src/agent/tools/fs/search_replace.rs` (tool wrapper) |

The flexible search-replace engine is a Rust port of Aider's Python implementation. What was taken:

- **`flexible_search_replace()`** — tries a matrix of strategies × preprocessors until a match is found, mirroring Aider’s “fallback ladder”.
- **`Preproc` struct** — the `strip_blank_lines` / `relative_indent` flag pair that drives the four preprocessing combinations.
- **`strip_blank_lines()`** — explicitly matches Aider’s newline stripping behavior (documented inline in OMEN).
- **`RelativeIndenter`** — relative-indentation normalisation ported from Aider's `RelativeIndenter` class.

The `search_replace` tool advertises itself as “Apply an Aider-style SEARCH/REPLACE edit to a file.”

---

### [Schreibmaschine] *(private)* — Multi-cursor editor

| | |
|---|---|
| **Source file** | Schreibmaschine's editor implementation |
| **OMEN file** | `src/editor_core.rs` (editor buffer + cursor model) |

OMEN's `EditorBuffer` is directly adapted from Schreibmaschine's editor. What was taken:

- **`EditorBuffer` struct** with multi-cursor support — stores a `Vec<Cursor>` and all editing state.
- **Undo/redo history** — snapshot-based history stack.
- **Grapheme-aware cursor movement** — all cursor operations use `unicode_segmentation` to step over grapheme clusters correctly, preserving multi-byte character handling.
- **Unicode-safe selection** — selection ranges computed in grapheme units, not byte offsets.
- Text splitting and position calculation utilities in the lower half of the file.

---

### [GPT Researcher](https://github.com/assafelovic/gpt-researcher) — Deep research orchestration loop

| | |
|---|---|
| **Source file** | GPT Researcher's multi-agent orchestration loop |
| **OMEN file** | `src/agent/tools/research/deep_research.rs` (tool implementation) |

The `deep_research` tool implements GPT Researcher’s pipeline shape. What was taken:

- **`generate_sub_queries()`** — query expansion for broader coverage.
- **`summarize_source()`** — per-source “what matters for this topic?” summarization.
- **`synthesize_report()`** — synthesis step that cites sources by number.
- **Orchestration loop** — sub-queries → parallel search → URL dedupe → parallel reads → sequential summaries → final synthesis.

---

### [Mem0](https://github.com/mem0ai/mem0) — Three-tier memory system

| | |
|---|---|
| **Source file** | Mem0's memory tier architecture |
| **OMEN file** | `src/memory/mod.rs` (SQLite memory tiers) + `src/storage/postgres.rs` (Postgres schema) |

OMEN's persistent memory system is built on Mem0's three-tier design. What was taken:

- **Tiering** (`MemoryTier`) — Working / Episodic / Factual.
- **Searchable store** — tags + content are indexed (SQLite FTS5 best-effort; Postgres `to_tsvector`).

Not implemented (yet) from Mem0’s broader direction:

- embedding-based retrieval and ranking (OMEN currently relies on FTS + deterministic graph/index tools)
- automated “memory manage” policies (decay, contradiction resolution, consolidation)

---

### [MemGPT / Letta](https://github.com/cpacker/MemGPT) — Session paging/eviction pattern

| | |
|---|---|
| **Source file** | MemGPT's archival and recall memory compaction |
| **OMEN file** | `src/storage/sqlite.rs` + `src/storage/postgres.rs` (session summary columns) |

OMEN stores an optional per-session **summary** alongside message history. This is a concrete “paging/eviction slot” inspired by MemGPT/Letta: when the active context gets long, the system can compact earlier parts of the conversation into a summary and keep going.

Not implemented (yet) from MemGPT/Letta’s broader approach:

- automatic, learned archival/recall policies (OMEN currently has the storage slot; policy is intentionally conservative)

---

### [Jina AI Reader](https://github.com/jina-ai/reader) — r.jina.ai URL text extraction

| | |
|---|---|
| **Source file** | Jina AI Reader API integration pattern |
| **OMEN file** | `src/agent/tools/web/read_url.rs` |

The `read_url` tool integrates Jina's Reader API. What was taken:

- **URL transformation** — rewrite `https://example.com/...` to `https://r.jina.ai/https://example.com/...` (when enabled) to get cleaner prose.
- **Pragmatic fallback** — if the URL isn’t `http/https`, OMEN falls back to fetching directly.

Note: due to issues with 405 messages and direct violation of "local first" principle, jina AI reader has been superceded by a local implementation.

---

## 2. Raided Code Patterns

Specific patterns studied from `raided_repos/` and implemented (or consciously *not* implemented) in OMEN.

- Snippets/notes live in `raided_repos/LOOP_PROTECTION_SNIPPETS.md`.
- Implementation lives primarily in `src/agent/session.rs` (loop guards) and `src/app_core/tool_policy.rs` (tool prompting policy).

---

### [mini-swe-agent](https://github.com/SWE-agent/mini-swe-agent) — Hard step & cost limits

| | |
|---|---|
| **Source file** | `mini_swe_agent/core/agent.py` (`AgentConfig` + `query()`) |

The pattern of enforcing a hard “tool-call step limit” per user turn:

```python
# Original pattern from mini-swe-agent
if 0 < self.config.step_limit <= self.n_calls or 0 < self.config.cost_limit <= self.cost:
    raise LimitsExceeded(...)
```

Implemented in OMEN as:

- `SecurityConfig.max_steps` (configurable)
- loop-guard enforcement in `src/agent/session.rs` (disables tool use after the max is reached)

Not implemented:

- cost budget tracking (`cost_limit`) — OMEN currently does not compute per-turn $ cost.

---

### [AgentGuard](https://github.com/dipampaul17/AgentGuard) — Emergency stop / budget tracking *(considered)*

| | |
|---|---|
| **Source file** | AgentGuard cost tracking module |

Considered for future: real-time budget tracking with escalation modes (throw / notify / kill).

```javascript
// Original pattern from AgentGuard
if (newTotal >= config.limit) {
    emergencyStop('COST LIMIT EXCEEDED');
}
function emergencyStop(reason) {
    if (config.mode === 'kill') { process.exit(1); }
}
```

Why it is not implemented (yet):

- OMEN needs a clear, provider-agnostic cost model (local models, self-hosted APIs, different pricing).
- Step-limits + confirmation policies already cover the “runaway agent” failure mode well enough for now.

---

### [agent-loop](https://github.com/AlessandroAnnini/agent-loop) — Repetition detection via tool-call signatures

| | |
|---|---|
| **Source file** | `loop_control.py` |

The pattern of hashing/normalizing tool call arguments to detect repetition and cycles:

```python
# Original pattern from agent-loop/loop_control.py
def create_tool_signature(tool_name, tool_input):
    normalized = json.dumps(tool_input, sort_keys=True, default=str)
    arg_hash = hashlib.sha256(normalized.encode()).hexdigest()[:12]
    return (tool_name, arg_hash)

def detect_repetitive_behavior(tool_history):
    # Detect identical calls 5 times in a row
    if len(set(last_five)) == 1: return True
    # Detect alternating patterns (A, B, A, B, A, B)
    if last_six[0]==last_six[2]==last_six[4] and last_six[1]==last_six[3]==last_six[5]: return True
```

Implemented in OMEN (adapted) in `src/agent/session.rs`:

- **Consecutive identical tool+args** guard (3×) — “doom loop” warning.
- **Recent-history cycle** guard — detect the same tool+args recurring within a bounded window.
- **Alternating A→B→A** guard — explicit “break the cycle” warning.

Note: OMEN uses a stable Rust-side hash of the tool name + JSON arguments (not necessarily SHA-256).

---

### [VebGen](https://github.com/vebgenofficial/vebgen) — Action cycle detection (circuit breaker)

| | |
|---|---|
| **Source file** | `adaptive_agent.py` |

Two patterns from VebGen's adaptive agent:

**Circuit breaker — A→B→A cycle detection:**
```python
# Original pattern from vebgen/adaptive_agent.py
if (current_signature == recent_action_signatures[-2] and
    current_signature != recent_action_signatures[-1]):
    context_manager.add_work_history(f"⚠️ LOOP DETECTED: {pattern}")
    break
```

**Consecutive failure escalation:**
```python
consecutive_error_count += 1
if consecutive_error_count >= 3:
    break  # Escalate: same action failed 3 times
```

Both implemented in OMEN's tool execution loop to break gracefully out of stuck states and inject a loop-detection note into the context.

---

### [self-correction-llm-papers](https://github.com/teacherpeterpan/self-correction-llm-papers) — Iterative self-refinement *(considered)*

| | |
|---|---|
| **Source file** | Curated research paper collection |

Considered direction: Self-Refine (Generate → Critique → Refine) as a structured alternative to naive “retry loops”.

Why it is not implemented (yet):

- OMEN’s orchestration loop currently prioritizes deterministic safety gates (confirmation + loop guards) over multi-pass self-refinement.
- A proper Self-Refine implementation needs clear “failure signals” and bounded retry policies per tool/step.

---

## 3. Studied Repositories

Projects studied for design patterns, architectural ideas, or as integration targets. No code was directly ported — these shaped OMEN's design decisions.

| Project | URL | What OMEN drew from it | OMEN component |
|---|---|---|---|
| **Phosphorous / TermIDE** | *(private repository)* | File tree widget design, PTY terminal integration, ratatui app skeleton, theme system layout | `src/ui/tree_view.rs`, overall TUI structure |
| **Claude Code** | https://github.com/anthropics/claude-code | Tool trait interface design, agent loop structure (call → parse → execute → respond), system prompt organisation | `src/agent/`, `ToolRegistry` |
| **Continue** | https://github.com/continuedev/continue | Context provider architecture: how to retrieve, rank, and inject multiple context sources (files, docs, web) before an LLM call | `Session` context assembly |
| **Codex CLI** | https://github.com/openai/codex | `require_confirmation` safety gating before shell execution; sandboxed command execution model | `execute_command`, `run_test` tools |
| **LLM CLI** | https://github.com/simonw/llm | SQLite-first conversation logging; lightweight plugin architecture where each plugin is a self-contained module | Storage design |
| **Mistral Vibe** | https://github.com/mistralai/mistral-vibe | YAML-defined tool/skill specification format — each skill declared as structured metadata | Plugin YAML format |
| **Qwen Code** | https://github.com/QwenLM/qwen-code | Tool schema conventions; context window management strategy | Tool specifications |
| **VebGen** | https://github.com/vebgenofficial/vebgen | Planner + executor separation; zero-token AST analysis via tree-sitter instead of feeding source to the LLM | `plan_create` / `plan_advance` tool design |
| **GraphRAG** | https://github.com/microsoft/graphrag | Knowledge graph construction and community detection concepts for multi-hop retrieval over large corpora | Memory and documentation search design goals |
| **Hermes Agent** | https://github.com/NousResearch/hermes-agent | FTS5-backed session search and cross-session recall patterns; skill/tool persistence design | `src/memory/mod.rs` FTS5 schema |
| **GhidraMCP** | https://github.com/LaurieWired/GhidraMCP | MCP server that bridges Ghidra to any MCP client. OMEN implements an MCP client (`src/mcp/`) that connects to a user-run GhidraMCP instance — the end user must acquire and run GhidraMCP separately. | `src/mcp/` client module |

---

## 4. Research Materials

Papers and documentation studied during development to inform design decisions.

- **Circular Reasoning: Understanding Self-Reinforcing Loops in Large Reasoning Models** (arXiv:2601.05693v1) — Informed (and justified) OMEN’s explicit loop guards in `src/agent/session.rs` (step limit, repetition/cycle detection, alternating pattern detection, and “stop retrying” escalation).
- **A Functional Software Reference Architecture for LLM-Integrated Systems** (Bucaioni et al., 2025) — Considered as background for ARCHON’s “sovereign core” framing (events/commands/state separation and explicit side-effect gateways).
- **Function Calling — Mistral Docs** — Reference for tool/function call schemas that work well with local LLM servers (LM Studio / OpenAI-compatible APIs).
- **Meta's structured prompting technique for code review** (article) — Inspired using structured, prose-first tool descriptions and consistent “system prompt sections” rather than relying on raw JSON alone.
- **Codebase-Memory** (arXiv:2603.27277v1) — Reinforced the choice of deterministic (tree-sitter) indexing into a persistent graph store (`graph_index` + `GraphStore`) instead of LLM-extracted graphs.
- **TDAD: Test-Driven Agentic Development** (arXiv:2603.17973v2) — Informed the `impact_analyze` direction: expand an impact set from graph edges before making edits / picking validations.

---

*SloppaTech SlopWare, 2026*
