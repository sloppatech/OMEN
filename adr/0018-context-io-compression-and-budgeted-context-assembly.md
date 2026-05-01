<!-- OMEN: do not delete or modify this file unless explicitly instructed. -->
# ADR 0018: Context I/O Compression and Budgeted Context Assembly

- Status: Implemented (2026-04-17)
- Owners: repo maintainers
- Related:
  - ADR 0003 (Structured Context and AST NIT)
  - ADR 0004 (Graph Memory and Context Pipeline)
  - ADR 0007 (Context Window Resilience)
  - ADR 0009 (Context Compaction Improvements)
  - ADR AUX 0005 (Module Summary Documents)
- External inspiration:
  - `https://github.com/yvgude/lean-ctx`
  - `https://leanctx.com`

---

## Context

OMEN already performs substantial context reduction, but it does so mostly at the **semantic and
architectural** level:

- Structured Context Packets (SCP) provide deterministic, persisted context bundles.
- The graph store and `repo_map*` tools reduce raw source trees into navigable structure.
- `document_codebase`, docs ingestion, and module summaries convert source into reusable technical
  documentation.
- Context compaction maintains running summaries and trims older conversation state when token
  pressure rises.

That is the right direction and should remain OMEN's primary strategy. However, there is still a
different class of waste in the system: **context I/O waste**.

Examples:

- repeated rereads of large files when only small deltas changed,
- verbose shell output that is only partially relevant,
- repeated path listings and diagnostics with poor signal-to-token ratio,
- assembling prompts without an explicit ranked token budget across all candidate sources,
- re-sending content the model has effectively already seen in near-identical form.

The `lean-ctx` project is useful here as a reference point. It is not a competing architecture to
OMEN; it is primarily a **transport and context-surface optimization layer** around coding agents.
Its strongest ideas are not "replace the runtime", but:

- compress noisy command output,
- prefer map/delta summaries over raw rereads,
- deduplicate already-seen context,
- fill a target budget with the best available context instead of dumping everything,
- keep these optimizations agent-facing and operationally cheap.

The architectural question is therefore:

> How should OMEN adopt LeanCTX-style context I/O savings without weakening SCP, graph memory,
> docs, or replayable context provenance?

---

## Decision

OMEN should adopt a **secondary context-efficiency layer** focused on **I/O compression, delta
reuse, deduplication, and budgeted assembly**, while keeping SCP/graph/docs as the primary
semantic context surface.

The design principle is:

- **Semantic reduction first**
  - Prefer SCP, graph-derived context, repo maps, docs, and summaries whenever available.
- **I/O compression second**
  - When raw file reads, shell output, or diagnostics are still needed, minimize token cost before
    those artifacts reach the model.
- **Deterministic provenance always**
  - Compression may change representation, but it must not make the agent-visible context
    untraceable or irreproducible.

OMEN should therefore add first-class support for:

1. **compressed file/context views**,
2. **delta-aware rereads**,
3. **compressed shell/diagnostic projections**,
4. **deduplication against recently seen context**,
5. **budgeted context assembly** with explicit ranking and token accounting.

OMEN should **not** become a shell-hook-first system or depend on external aliases as its primary
interaction model.

---

## Design

### 1. Compression is a representation layer, not a new memory system

This ADR does not replace:

- `repo_map`,
- `repo_map_focus`,
- SCP artifacts,
- graph queries,
- docs search,
- module summaries,
- conversation compaction.

Instead it adds a lower layer underneath raw reads and noisy command output.

Suggested internal abstraction:

- `ContextArtifact`
  - a normalized agent-visible item with:
    - `kind` (`file_map`, `file_delta`, `shell_summary`, `diagnostic_summary`, `scp`, `repo_map`, ...)
    - `source`
    - `content`
    - `content_hash`
    - `basis_hash` / `delta_from` when applicable
    - `token_estimate`
    - `provenance`
    - `compression_mode`

This gives OMEN one common shape for both semantic context and compressed I/O context.

### 2. Add compressed file-read modes

OMEN should support raw file reads only when justified. Otherwise, file retrieval should prefer
compressed representations.

Recommended modes:

- `raw`
  - unchanged existing behavior; full text when exact source is needed.
- `map`
  - compact structural summary: file path, exports, imports, notable symbols, rough sections,
    line count, and optional dependency hints.
- `delta`
  - summarize only changes since a known basis hash or last-seen version.
- `focus`
  - include only lines/sections relevant to a symbol, error span, or query result.
- `hybrid`
  - structural map plus small exact snippets at referenced loci.

This should integrate with existing tools rather than introducing a disconnected parallel family.
In practice that means extending current source/context tools with a `representation` or `mode`
parameter where appropriate.

### 3. Add compressed shell and diagnostics views

The shell output problem is materially different from the source-code problem. Compilation logs,
test failures, `git status`, directory listings, and tool diagnostics are often token-heavy but
highly compressible.

OMEN should add a command-output summarization layer with rules such as:

- collapse repetitive path listings,
- preserve counts, exit status, changed files, and top errors,
- retain error spans and causal lines,
- group duplicate compiler/test failures,
- retain raw output as an artifact for audit and drill-down,
- expose the compressed form to the model by default.

This should be implemented inside OMEN's command/tool surfaces, not via mandatory shell aliases.

### 4. Add context deduplication and seen-content tracking

OMEN should track recently exposed context by stable hashes so that prompt assembly can avoid
re-sending near-identical material.

Required properties:

- hash exact raw content,
- hash compressed content separately,
- record source path + representation mode + basis hash,
- support "already seen in this session" checks,
- support "same source, newer delta available" checks,
- never hide content silently when exact replay is requested.

The point is not perfect novelty detection. The point is to stop paying repeatedly for equivalent
context.

### 5. Add budgeted context assembly as a first-class step

OMEN currently has many context sources but should become more explicit about the final packing
step.

Before an LLM call, OMEN should be able to:

1. gather candidate artifacts,
2. score them for task relevance,
3. prefer compressed forms unless raw text is necessary,
4. deduplicate semantically equivalent items,
5. fit the final bundle into a target token budget,
6. emit an audit trail of what was included and what was dropped.

That assembly step should be configurable per use case:

- planning,
- patch generation,
- debugging,
- docs search / summarization,
- eval replay.

This is where LeanCTX-style "budget fill" ideas fit OMEN best.

### 6. Prefer native OMEN integration points

The initial integration points should be:

- `repo_map*` adjunct output paths,
- SCP build/load pipeline,
- docs search result packing,
- command/tool output summarization before LLM exposure,
- conversation compaction handoff,
- selfmod planning context assembly.

The initial implementation should **not** depend on:

- shell alias injection,
- replacing existing tools with external binaries,
- opaque MCP-only transport tricks,
- hidden compression outside OMEN's audit trail.

### 7. Keep replayability and operator control

Compression is valuable only if it remains inspectable.

Therefore:

- each compressed artifact should have a recoverable basis,
- operators should be able to request raw view vs compressed view,
- audit artifacts should record the selected representation,
- tests should verify token reduction and information retention on known tasks,
- high-risk operations may force raw context when compression confidence is low.

---

## Consequences

### Positive

- Reduces token waste that SCP/graph/docs do not directly address.
- Makes repeated file reads and command outputs materially cheaper.
- Improves context packing discipline before LLM calls.
- Preserves OMEN's architecture by treating compression as a support layer, not a new control
  plane.
- Creates a measurable optimization surface for evals: token cost, information retention, repair
  success, and latency.

### Negative

- Adds another layer of representation logic that can hide needed evidence if designed poorly.
- Increases implementation complexity in already-sensitive context plumbing.
- Requires careful evaluation; compression failures are subtle and task-dependent.

### Neutral but important

- This ADR does not claim that compression alone improves agent quality. It mainly improves cost,
  packing efficiency, and the probability that the right evidence fits in the window.
- OMEN should remain willing to bypass compression when exact raw text is the safer choice.

---

## Non-Goals

- Replacing SCP, graph memory, docs, or repo maps with a compression-only system.
- Making OMEN depend on external shell hooks or aliases for core operation.
- Introducing lossy compression for audit trails with no path back to the original artifact.
- Building a generic second memory subsystem separate from existing context and docs pipelines.
- Chasing maximal compression ratios at the expense of repair sufficiency.

---

## Completion Plan (Updated 2026-04-16)

ADR 0018 should be considered complete only when both halves of the ADR land in the same
milestone:

1. **source-context compression and budgeted prompt packing**
2. **shell/diagnostic compression with raw-artifact retention**

The retrieval-context split that was already introduced in the chat path is the first migration
step, not the finished architecture.

### Implementation Status Legend
- ✅ Done — implemented and tested
- 🟡 Partial — scaffolding in place, not yet load-bearing
- ❌ Not started

### 1. Introduce a first-class `ContextArtifact` layer — ✅ Done

Implemented in `src/app_core/context_artifacts/`:

- `mod.rs`: `ContextArtifact`, `ArtifactKind` (15 variants), `CompressionMode` (5 variants),
  `ArtifactPriority` (4 variants), `hash_content()` (SHA-256), `estimate_tokens()`
- `assembly.rs`: `DropReason`, `DroppedArtifact`, `PromptAssemblyPlan`, `ContextAssembler`
  with priority-sort → dedup → budget-gate → seen-set record pipeline
- `seen_set.rs`: `SeenSet` with LRU eviction at `max_entries`, `is_duplicate()`,
  `last_basis_for()`, `last_content_hash_for()`, `record()`

`Session` carries `seen_set` and `active_artifacts`; router/SCP/retrieval state is normalized
into artifact candidates before each LLM call, and `seen_artifact_count` is synced into the Arc
used by `context_status`.

### 2. Make prompt assembly the only packing step before LLM calls — ✅ Done

Implemented in `src/agent/session/prompt_assembly.rs` and `src/app_core/prompt_assembly/`:

- `Session::messages_for_llm()` now gathers candidate artifacts, selects a profile, runs
  `ContextAssembler`, records an `AssemblyPlanSnapshot`, and renders managed system messages
  through `app_core::prompt_assembly`
- `src/app_core/prompt_assembly/mod.rs` stores per-session assembly snapshots and seen-file bases,
  renders artifact messages, and splits the latest raw user message from paged history
- prompt ordering is now load-bearing and deterministic:
  1. base system prompt
  2. router policy artifacts
  3. active plan artifact
  4. structured semantic artifacts (`SCP`, retrieval, docs, repo map, shell/file context)
  5. latest user message
  6. conversation history window

### 3. Replace ad-hoc hidden retrieval injection with artifact-backed packing — ✅ Done

`set_retrieval_context_prompt()`, `set_structured_context_prompt()`, and router-policy updates now
feed `active_artifacts`; `messages_for_llm()` no longer relies on direct hidden-history stacking
for `[SCP]` / `[RETRIEVAL]` / router payloads.

`src/agent/session/compaction.rs` also excludes managed hidden system blocks from paged
conversation history, so retrieval/context transport stays invisible to the displayed transcript.

### 4. Add compressed file/context representations — ✅ Done

`read_file` now supports `view: raw|map|focus|delta|hybrid` in
`src/agent/tools/fs/read_file.rs`.

- `delta` returns either an unchanged marker or a compact changed-region summary with explicit
  basis/current hashes and numbered old/new snippets
- `hybrid` returns a structural map plus exact snippets at the queried or top structural loci
- all non-raw views continue to run through `ReadTracker` for turn-local dedup/caching

Default policy now implemented through profile selection and raw-fallback behavior:

- planning/debugging/default: prefer `map` or `hybrid`
- symbol/span follow-up: prefer `focus`
- patch application or low-confidence: force `raw`
- reread of previously seen file with valid basis: prefer `delta`

### 5. Add seen-content tracking and delta-aware rereads — ✅ Done

`SeenSet` tracks `source + representation + basis_hash + content_hash` per session (LRU,
max 200 entries), and prompt assembly now consults it to suppress repeated non-critical
artifact resends.

For tool-facing delta rereads, `src/app_core/prompt_assembly/mod.rs` maintains a session-scoped
seen-file basis store. `read_file(delta)` records raw file bases on fresh reads and uses the last
seen basis for safe fallback, unchanged detection, and compact changed-region output.

### 6. Add compressed shell and diagnostic projections — ✅ Done

Implemented in `src/app_core/command_output/compress.rs`:

- `CompressedShellOutput`: summary + raw stdout/stderr + exit code + dual content hashes
- `compress_shell_output()`: path-listing collapse (>5 paths), error dedup (max 8 unique),
  causal-context preservation (radius=2), omission counts
- `to_artifact()` converts to `ContextArtifact(kind=ShellSummary|RawCommand)` with provenance
  and raw-content basis linkage
- Wired in `bus_commands.rs` for `execute_command`, `git_log`, `git_status`, `file_diff`
- Exit code parsed from `EXIT_CODE:` prefix added by `execute_command`
- compressed shell output is now registered as turn-local prompt artifacts instead of only
  replacing tool result strings in-place

5 unit tests: exit_code_preserved, error_lines_surfaced, path_listings_collapsed,
raw_output_retained, hashes_differ_for_summary_vs_raw.

### 7. Add budget policy per use case — ✅ Done

`ContextAssemblyConfig` now lives in `src/config/context_assembly.rs` and includes a `profiles`
subtree with:

- `planning`
- `debugging`
- `patch_generation`
- `docs_or_summary`
- `eval_or_replay`

Each profile sets token-budget percentage, compressed-vs-raw preference, boosted artifact kinds,
and forced-raw artifact kinds. `Session::select_assembly_profile()` chooses the active profile
deterministically from query/turn cues before assembly.

### 8. Add operator visibility and replay hooks — ✅ Done

`context_status` now reports the latest assembly profile, included/dropped counts, and token total
for the current session. `context_explain` exposes the latest assembly manifest alongside SCP
provenance when available.

`SystemEvent::PromptAssemblyCompleted` persists a compact assembly summary into the audit stream
via `app_core/archon.rs`. No dedicated TUI overlay was added; audit + tool visibility is the
completion scope for this ADR.

### 9. Keep module boundaries surgical — ✅ Done

Implemented modules:
- `src/app_core/context_artifacts/` — artifact types, assembler, seen-set
- `src/app_core/command_output/` — shell compression
- `src/app_core/prompt_assembly/` — prompt rendering, session-scoped assembly snapshots,
  seen-file bases

`context_pipeline.rs` remains the SCP-specific builder/orchestrator. `Session` now orchestrates
prompt assembly without absorbing shell/file compression internals.

The completion work should be split into narrow modules, for example:

- `app_core/context_artifacts/*`
- `app_core/prompt_assembly/*`
- `app_core/command_output/*`

`Session` should orchestrate prompt assembly, not own all compression logic.

`context_pipeline.rs` should remain the SCP-specific builder/orchestrator, not the catch-all home
for every ADR0018 feature.

---

## Validation and Acceptance Criteria

ADR 0018 is complete when all of the following are true:

### Prompt assembly

- candidate artifacts are gathered, ranked, deduplicated, and packed deterministically
- compressed artifacts beat raw artifacts by default when policy allows
- raw artifacts are preserved when a profile or operation requires exact text
- dropped artifacts are recorded with explicit reasons

### File/context compression

- `map`, `focus`, `delta`, and `hybrid` views are deterministic
- delta-aware rereads use basis hashes correctly
- low-confidence delta generation falls back safely
- repeated unchanged rereads stop paying full raw-context cost

### Shell/diagnostic compression

- repeated compiler/test errors are grouped without losing primary spans
- large directory/status outputs collapse to counts + representative items
- long successful command output compresses without losing exit status or key summaries
- raw command output remains recoverable and linked to the compressed artifact

### Transcript behavior

- visible user chat remains user-authored only
- turn-local retrieval/shell context reaches the model without polluting the transcript
- legacy prefixed retrieval blocks remain hidden in displayed history

### Evaluation

The ADR should be evaluated on planning, debugging, and selfmod-adjacent tasks using:

- token reduction
- latency reduction
- information-retention checks
- regression rate
- task success / repair sufficiency

Compression policy should be tuned for repair sufficiency, not for maximizing headline
compression ratios.

### Completion Evidence (2026-04-16)

Focused verification that passed after the final ADR0018 wiring:

- `cargo test prompt_assembly -- --nocapture`
- `cargo test read_file -- --nocapture`
- `cargo test context_explain -- --nocapture`
- `cargo test context_status -- --nocapture`
- `cargo test 'agent::session::tests::' -- --nocapture`
- `cargo test agent_session_rs_ratchet -- --nocapture`

`cargo test -- --nocapture` still fails on the repository's existing module-size guardrail set
(including oversized UI modules plus already-oversized core files such as `bus_commands.rs`,
`agent_orchestrator.rs`, and `state/archon.rs`). ADR0018 functional coverage is green.

---

## Recommendation

Adopt LeanCTX-style ideas as **OMEN-native context I/O optimizations**, not as a replacement for
OMEN's context architecture.

The correct synthesis is:

- keep SCP + graph + docs + summaries as the semantic backbone,
- add compressed file views, shell summaries, deduplication, and budgeted packing beneath that
  backbone,
- require provenance and replayability for every compressed artifact,
- evaluate repair sufficiency instead of optimizing for headline compression numbers alone.
