# ADR 0024: Selfmod Tool-Workflow Guidance

- Status: Accepted (2026-04-19)
- Owners: repo maintainers
- Related:
  - ADR 0005 (Phase 5 Self-Modification Surgicality — selfmod loop)
  - ADR 0010 (Search-Replace Selfmod Interface)
  - ADR 0003 (Phase 4 Structured Context and AST-NIT)

---

## Context

Observation from a Apr-19 session (Gemma 4-26b-a4b): the model correctly navigated the
selfmod gate (`selfmod_plan` → `selfmod_apply`) but used `grep_files` + `read_file` for
codebase discovery instead of the indexed search tools (`index_status` → `codebase_index`
→ `codebase_search_symbol`). This is training-data default behaviour — models gravitate to
grep/read because that pattern is universal, not because OMEN's indexed tools were
suggested.

This manifests as two problems:

1. **Context inefficiency.** Reading whole files with `read_file` consumes far more tokens
   than retrieving the same information via `codebase_search_symbol`, which returns only
   the symbol's file, line range, and signature. On smaller-context models (≤32 k) this
   headroom matters critically for multi-step selfmod tasks.

2. **Task failure via misorientation.** Without a structural overview (`repo_map_lite`) and
   symbol-level lookup, the model cannot reliably identify *where* in the codebase to add
   new code. In the session above, Gemma created YAML template files and a hello-world
   directory rather than the Rust implementation because it never understood the existing
   `src/` structure.

The `[ROUTER]` injection for EditPatch intent contained only three generic lines. No
concrete workflow was prescribed. The `document-module.yaml` snippet already demonstrated
the correct index-first pattern but snippets require manual invocation and are never
auto-injected.

---

## Decisions

### 1. Inject selfmod workflow into `[ROUTER]` guidance

In `router_prompt_for_allowlist()` (`src/app_core/tool_router.rs`), detect when
`selfmod_plan` or `selfmod_apply` is present in the allowlist and append a concrete
five-step workflow block. This fires automatically for any turn where selfmod is active —
no model-specific tuning required.

The workflow is injected as ordered steps, not as vague advice:

```
1. index_status → codebase_index (if stale) → repo_map_lite
2. codebase_search_symbol / codebase_search to locate relevant code
   (NOT read_file or grep_files for discovery)
3. read_file with start_line/end_line for targeted symbol inspection only
4. selfmod_plan with search_replace_blocks
5. selfmod_apply — review diagnostics; revise and retry if rolled back
```

**Rationale for ordered steps vs. vague guidance:** Models follow procedural lists more
reliably than advisory sentences. The step numbering creates an implicit progress anchor
that reduces hallucination mid-task.

### 2. Add pre-condition hint to `selfmod_plan` tool description

The tool's LLM-facing description string (the one sent in the tools schema on every
request) is updated to include a "BEFORE calling this" clause pointing to
`index_status → codebase_index → codebase_search_symbol`. This ensures the guidance is
present even when the `[ROUTER]` injection is suppressed or absent.

### 3. Extend EditPatch intent keywords

The `HeuristicToolRouter` EditPatch keyword list lacked `"scaffold"`, `"scaffolding"`,
`"feature"`, `"selfmod"`, `"adr"`, `"write"`, `"add"` — common phrasings for selfmod
requests. These are added so the router reliably triggers and the selfmod workflow block is
injected for the typical vocabulary used when asking OMEN to implement something.

### 4. Add `selfmod-workflow.yaml` seed snippet

A new seed snippet mirrors the five-step workflow as a manually-invokable template
(following the pattern of `document-module.yaml`). It is seeded to
`~/.config/omen/snippets/selfmod-workflow.yaml` on first run if absent.

The snippet serves two purposes: it is a user-invokable shortcut for selfmod tasks, and
it acts as living documentation of the canonical tool sequence.

---

## Non-Goals

- Enforcing tool order programmatically (blocking `selfmod_plan` if index is not fresh) —
  too brittle; the index may legitimately not be available (Postgres-only) or may be fresh
  from a prior turn. Guidance is preferred over enforcement here.
- Modifying the snippet auto-injection pipeline — snippets remain manually invoked. The
  `[ROUTER]` injection is the auto-injection path.
- Changing how `selfmod_apply` validates changes — validation logic is unchanged.

---

## Success Criteria

- `[ROUTER]` system message for EditPatch turns where selfmod is active contains the
  five-step workflow block (verifiable via `context_explain` inside OMEN)
- `selfmod_plan` tool description in the tools schema includes the pre-condition clause
- Models in subsequent sessions attempt `index_status` / `codebase_search_symbol` before
  reaching for `read_file` for discovery tasks
- `selfmod-workflow.yaml` is seeded to `~/.config/omen/snippets/` on first run

---

## Implementation Notes (rolling)

- 2026-04-19: ADR proposed and implemented in the same session. Triggered by observation
  of Gemma 4-26b using grep/read for discovery instead of indexed search during a selfmod
  task. Changes landed in `tool_router.rs`, `selfmod_plan.rs`, and `main.rs`.
