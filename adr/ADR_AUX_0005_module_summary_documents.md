<!-- OMEN: do not delete or modify this file unless explicitly instructed. -->
# ADR AUX 0005: Module Summary Documents for `document_codebase`

- Status: Implemented (2026.04.13)
- Owners: repo maintainers
- Related:
  - ADR AUX 0001 (External Docs Ingestion — `document_codebase` implementation)
  - ADR 0003 (Phase 4 Structured Context and AST NIT — cognition base and repo map)
  - ADR 0004 (Phase 4 Graph Memory — graph store as dependency source)

---

## Context

`document_codebase` currently produces one `.md` file per symbol (fn/struct/enum/trait)
under `DOCUMENTATION/{rel_path}/{stem}/`. This gives dense, accurate per-symbol reference
documentation, but there is no document that answers the higher-level question: *"what is
this module for, how does it work as a whole, and how do its parts relate?"*

When the agent (or a human) navigates to `src/graph_store/`, the first thing they want is a
one-page orientation — not a list of 40 individual function docs. The per-symbol docs are
the reference layer; the module summary is the conceptual layer that makes the reference
layer navigable.

This is also directly relevant to OMEN's cognition base: the `repo_map` tool gives file
structure, the NIT gives symbol names, but neither explains module intent. A
`_module_summary.md` in each directory fills that gap and can be injected into the system
prompt context at a much lower token cost than the full symbol set.

---

## Decisions

### D1: Output Layout

After all symbols in a directory are documented, `document_codebase` writes a
`_module_summary.md` at the `DOCUMENTATION/{rel_path}/` level (sibling to the per-file
subdirectories):

```
DOCUMENTATION/
  src/
    graph_store/
      _module_summary.md          ← this ADR
      mod/
        GraphStore.md
        new.md
        insert_file.md
        ...
      edges/
        insert_edge.md
        ...
    app_core/
      _module_summary.md
      bus_commands/
        ...
  _crate_summary.md               ← optional; see D4
```

The `_` prefix ensures the summary sorts before per-file directories in any alphabetical
listing and is visually distinct from symbol docs.

### D2: Summary Content Schema

Each `_module_summary.md` follows a fixed schema so it can be parsed and injected
deterministically:

```markdown
# Module: `src/graph_store`

## Purpose
One-paragraph description of what this module does and why it exists in the broader
architecture.

## Architecture
How the main components interact. Key data flows. Invariants the module maintains.

## Key Components

| Name | Kind | Role |
|------|------|------|
| `GraphStore` | struct | Primary handle; owns the DB connection pool |
| `insert_file` | fn | Upserts a file node; idempotent |
| `query_symbols` | fn | BFS expansion from seed symbols |

*(links to individual symbol docs omitted here for brevity; auto-generated in the real file)*

## Dependencies
- `src/app_core` — uses `EventBus` to emit graph update events
- `src/indexer` — consumes `Tag` structs as input to `insert_file`

## Entry Points
The primary public API surface: what a caller needs to know to use this module without
reading the internals.
```

The schema is enforced by the LLM prompt, not by post-processing — the same approach used
for per-symbol docs.

### D3: Generation Strategy — Synthesise from Symbol Docs

The LLM is not given the raw source code again. It is given:

1. **Directory path and file list** — `src/graph_store/mod.rs`, `src/graph_store/edges.rs`, …
2. **Symbol inventory** — for each symbol, its name, kind, and the first paragraph of its
   already-generated doc (extracted by reading the first non-heading paragraph of each
   `.md` file)
3. **Graph store edges** (if available) — outgoing `import` / `use` edges from the module's
   files, to ground the Dependencies section

This means the summary LLM call is cheap: it reads small text snippets, not source code.
It is also naturally downstream of the per-symbol pass — summaries are always generated
after the symbols they describe are documented.

**Prompt template (informative):**
```
You are writing a _module_summary.md for the Rust module at `{dir}`.

The module contains these symbols (name, kind, one-line description):
{symbol_inventory}

The module's files import from:
{dependencies}

Write the summary following the schema exactly. Be concise: this document orients a
developer in 30 seconds, not in 5 minutes.
```

### D4: Recursive Crate Summary (Optional)

If `module_summaries_recursive: true` is set, after all directory summaries are written,
generate a `DOCUMENTATION/_crate_summary.md` that synthesises from all module summaries
(same approach: first-paragraph extracts, not raw source). This gives a crate-level map
that can be injected as a single context block.

Default: `false`. The per-directory summaries are the primary value; the crate summary is
an optional extra pass.

### D5: Delta Caching

Module summaries participate in the same delta cache as symbol docs.

**State file:** `DOCUMENTATION/{rel_path}/_module_summary.state.json`

```json
{
  "input_hashes": {
    "src/graph_store/GraphStore.md": "<sha256>",
    "src/graph_store/insert_file.md": "<sha256>",
    ...
  },
  "generated_at": "<timestamp>"
}
```

**Staleness check:** Before generating a summary, hash all input symbol doc files. If any
hash differs from the stored value (or the state file is absent), regenerate. If all hashes
match, skip.

This means: if no symbols in a module changed since the last run, the summary is not
regenerated. If one symbol was updated (e.g. by a selfmod pass), only that module's summary
is regenerated — not all summaries.

### D6: New `document_codebase` Parameters

```
module_summaries: bool
  Generate _module_summary.md for each documented directory.
  Defaults to false (backward-compatible).

module_summaries_recursive: bool
  Also generate DOCUMENTATION/_crate_summary.md from all module summaries.
  Requires module_summaries: true. Defaults to false.

module_summary_force: bool
  Ignore state cache and regenerate all module summaries.
  Defaults to false. Does not affect per-symbol docs.
```

### D7: Integration with Cognition Base and `repo_map`

Module summaries are first-class inputs to the cognition base (ADR 0005). After generation:

- `docs_ingest_directory` can ingest `DOCUMENTATION/**/_module_summary.md` as a separate
  corpus tagged `module_summaries`
- `docs_semantic_search` with `crate: module_summaries` returns summaries by semantic
  similarity to a query
- `repo_map` can optionally include the first sentence of a module summary as a per-directory
  annotation in the map output, replacing the current empty-directory entries

This makes module summaries queryable at planning time, not just readable by humans.

---

## Non-Goals

- Replacing per-symbol docs — summaries synthesise from them, not instead of them
- Generating summaries for directories with zero documented symbols
- Real-time summary regeneration on every selfmod apply — summaries are regenerated on the
  next explicit `document_codebase` run, not automatically

---

## Success Criteria

- `document_codebase` with `module_summaries: true` produces `_module_summary.md` in each
  documented directory
- Summary content follows the schema (Purpose / Architecture / Key Components / Dependencies
  / Entry Points)
- Summary is not regenerated if no input symbol docs changed since last run (delta cache)
- `docs_semantic_search` can retrieve module summaries by query
- `repo_map` can annotate directories with the first sentence of their summary

---

## Implementation Notes (rolling)

- 2026-04-12: ADR proposed. Synthesis-from-symbol-docs approach chosen (cheap LLM call,
  naturally downstream of per-symbol pass). Delta cache reuses the same hash-based pattern
  as ADR 0014. Recursive crate summary kept optional to avoid forcing a full-codebase LLM
  pass on every run.
- 2026-04-13: Implemented partial in `document_codebase`: new flags
  `module_summaries`, `module_summaries_recursive`, and `module_summary_force`; summary
  generation writes `_module_summary.md`, `_module_summary.state.json`,
  `_crate_summary.md`, and `_crate_summary.state.json`. Deterministic Key Components /
  Dependencies sections are rendered in code; Purpose / Architecture / Entry Points are
  synthesized by the LLM with deterministic fallbacks. `repo_map`, `repo_map_lite`, and
  `repo_map_focus` now annotate directories with `[module] …` summary lines when
  `_module_summary.md` exists.
- 2026-04-13: Completed ingestion/query wiring. `docs_ingest_directory` now supports
  `corpus=module_summaries` and defaults the crate label to `module_summaries`; this mode
  ingests only `_module_summary.md` and `_crate_summary.md`. `docs_search` gained crate
  filtering plus the same `corpus=module_summaries` convenience alias, and
  `docs_semantic_search` now supports the alias as well. The module-summary corpus is now
  first-class across generation, ingestion, keyword search, semantic search, and repo-map
  projection.
