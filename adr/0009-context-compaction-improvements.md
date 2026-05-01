<!-- OMEN: do not delete or modify this file unless explicitly instructed. -->
# ADR 0009: Context Compaction Improvements (Raiding Targets from pi-mono)

- Status: Implemented (2026.04.11)
- Owners: repo maintainers
- Related:
  - ADR 0007 (Context window resilience)
  - ADR 0006 (Closed-loop eval + analyzer)

## Context

A survey of [pi-mono/coding-agent](https://github.com/badlogic/pi-mono/tree/main/packages/coding-agent)
identified three context-management techniques worth adopting. Before writing this ADR,
the current OMEN implementation was verified against each:

| Technique | pi-mono | OMEN (current) |
|---|---|---|
| Incremental summary feeding (prior summary fed into next compaction) | ✓ | ✓ (summary prompt includes “CURRENT SUMMARY”) |
| File tracking across compaction boundaries (CompactionDetails) | ✓ | ✓ (Context boundary block appended to summary) |
| Backward `keepRecentTokens` cut-point algorithm | ✓ | ✓ (`llm.keep_recent_tokens`, preserves recent window) |

All three techniques are now implemented in OMEN. This ADR documents the implementation
so the behavior stays stable and remains auditable.

### CompactionDetails — file state preserved across compaction boundaries

OMEN's compaction evicts old messages and replaces them with a prose summary
(Goal / Progress / Decisions / NextSteps). The summary captures *what happened*
but not *what the model was looking at*. In SML sessions and long research sessions,
the model reads files, then the context is compacted, then the model continues.
After compaction, the model has no reliable record of:

- which files it had read before the cut (stale vs. fresh reads)
- which files it had modified before the cut (the selfmod state at compaction time)

This causes post-compaction re-reads that waste turns, and in the worst case the
model assumes a file state that has been invalidated by modifications it no longer
"remembers" making.

OMEN now addresses this by tracking file activity between compactions and appending
it as a structured “context boundary” block.

### keepRecentTokens — preserve the active work window

OMEN triggers proactive pressure compaction at ≥75% context fill (ADR 0007) and still
needs to avoid cutting through the current task sequence. A backward `keepRecentTokens`
walk preserves the most recent token budget as-is and summarizes everything older,
keeping the active work window intact.

## Decision

### 1) CompactionDetails in session summary

Track two structured fields alongside the prose summary:

```
files_read_before_compaction:    Vec<String>   // paths read since last compaction
files_modified_before_compaction: Vec<String>  // paths written/patched since last compaction
```

These are populated by intercepting `read_file` and `selfmod_apply` tool completions
and accumulating them in `Session`. On summary update, the current accumulator is
snapshotted into the summary and then reset for the next compaction window.

On resume (`inject_on_resume`) or in the compaction summary injected at the head of
the new context window, include a structured block:

```
## Context boundary (files active before summary)
Read:     src/ui/menu.rs, src/app/menu_state.rs
Modified: src/ui/menu.rs
```

This gives the model ground truth about what it had been working on, eliminating
ambiguity about whether its knowledge of a file is current.

**Storage:** No schema change required. The existing `session_summary` text field
stores the prose summary; append the structured block as a fenced section within
the same field. Both are injected together.

### 2) Configurable `keep_recent_tokens` cut-point

`llm.keep_recent_tokens: usize` (default: 0 = disabled) controls where the cut happens
when eviction/compaction is necessary. When non-zero, the cut-point is chosen by
walking backward from the newest messages until accumulated token estimate exceeds the
budget, then cutting at a user-turn boundary.

This ensures the most recent coherent task sequence (e.g. the last complete selfmod
attempt) survives the cut intact.

## Implemented (2026.04.11)

### Slice A — CompactionDetails (file tracking)

1. `Session` tracks `files_read_since_compaction` / `files_modified_since_compaction`
   (`src/agent/session.rs`).
2. `Session::{record_file_read,record_file_modified}` are implemented in
   `src/agent/session/compaction.rs` with dedup + trimming.
3. Tool completions are intercepted in `src/app_core/tool_side_effects.rs`:
   - `read_file` → `record_file_read(path)`
   - `selfmod_apply` → load plan changes and `record_file_modified(path)` per change
4. Summary generation appends `## Context boundary (files active before summary)` and
   resets accumulators (`src/agent/session/compaction.rs`).

### Slice B — `keep_recent_tokens` cut-point

1. `keep_recent_tokens: usize` is part of `LlmConfig` (`src/config.rs`).
2. Compaction uses `Session::keep_recent_cut_index(...)` to compute a protected
   region when `keep_recent_tokens > 0` (`src/agent/session/compaction.rs`).

## Consequences

### Positive
- Post-compaction SML sessions have accurate file-state context, reducing wasted
  re-reads and preventing stale-state errors.
- `keep_recent_tokens` ensures active task sequences survive compaction intact.
- No schema migration required for Slice A.

### Negative / risks
- `record_file_read` adds a call site in the orchestrator for every tool completion;
  must be maintained as new tools are added. Mitigation: add to the tool completion
  dispatch path once, not per-tool.
- `keep_recent_tokens` adds a second knob alongside the 75%/90% thresholds; config
  surface grows slightly.

## Success criteria

- After a compaction event in an SML session, the next turn's context head includes
  a `## Context boundary` block listing files that were active.
- `cargo test` continues to pass.
- No regression in compaction quality (summary still covers Goal/Progress/Decisions/NextSteps).
