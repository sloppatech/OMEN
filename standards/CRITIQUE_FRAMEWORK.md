# OMEN Critique Framework

A guide for consistent code and documentation review of the OMEN project. Use the checklist for a quick pass; consult the rubric for reasoning behind each criterion.

---

## Part 1 — Quick Checklist

Run through this list during any review session. Items are grouped by category. Flag failures with a note; skip items outside the scope of the current change.

### Architecture / Layer Purity
- [ ] Does `app_core/state/archon.rs::apply()` contain only pure state mutation — no I/O, no async calls, no channel sends?
- [ ] Are all side effects routed through `bus_commands.rs` (`CommandBus`)?
- [ ] Do capabilities (LLM, storage, indexer) cross module boundaries only via traits (`LlmProvider`, `StorageRepo`, `Indexer`)?
- [ ] Is UI state (focus, pane visibility, overlays) owned by `ArchonState`, not by `app.rs` fields?

### Module Size & Surgicality
- [ ] Are new source files under ~20KB? (Files 20–40KB: note it. Files over 40KB: flag it and ask why it isn't split.)
- [ ] Does each file in `src/agent/tools/` contain exactly one tool?
- [ ] Does each file in `src/app_core/bus_commands_tests/` cover exactly one concern?
- [ ] If a module grew, is there a rationale (ADR or comment) for keeping it large?

### Naming Conventions
- [ ] Do `DomainEvent` and `SystemEvent` variants read as past-tense facts? (`MessageChunk`, `ToolCallCompleted` — not `OnMessageChunk`)
- [ ] Do `AgentCommand` variants read as imperative intent? (`StartChat`, `BeginToolBatch` — not `ChatStarted`)
- [ ] Are new identifier types (session IDs, model IDs) wrapped in newtypes rather than bare `String`s?
- [ ] Are state fields snake_case, event/command variants PascalCase?

### Documentation Currency
- [ ] Is every new `src/app_core/` module referenced in the file map in `README.md`?
- [ ] Does any new config key appear in the config table in `Markdown_Files/USER_GUIDE.md`?
- [ ] Does the relevant ADR reflect the current state of the feature (not just the original plan)?
- [ ] If a new tool was added, is it listed in `standards/TOOLS.md` (when that file exists)?

### Test Organization
- [ ] Are new tests placed in a `*_tests/` directory alongside the implementation, one concern per file?
- [ ] Do guardrail tests assert the key invariant (e.g., tool batch bracketing, reducer purity)?
- [ ] Are test fixtures in a shared `support.rs`, not duplicated across test files?

### Patch Scoring and Candidate Selection
- [ ] Does any scoring function use line count or character count as a patch-quality metric? (See `standards/patch-scoring.md` — **flag if yes**.)
- [ ] Does any scoring function mix line-count and character-count across patch formats? (**Flag if yes**.)
- [ ] Is `min_diff` or `min_diff_passing` the default candidate selection strategy? (Default must be `first_passing`.)
- [ ] Is the MoA selection result emitted as an audit event? (Required by ADR 0001.)

### LLM Ergonomics
- [ ] Can the purpose of a module be inferred from its filename alone?
- [ ] Is any state mutation happening outside `apply()` in the reducer? (This breaks LLM reasoning about state.)
- [ ] Are tool descriptions (in the tool's source file) accurate and complete enough for an LLM to choose the tool correctly?

### Clutter
- [ ] Are `UPDATE_*.md` files at the root still active? (If the refactor is done, they should be deleted or archived.)
- [ ] Are there orphaned planning docs that duplicate content now in ADRs?
- [ ] Are `ADR_AUX_*.md` files either in active use or promoted to a main ADR?

---

## Part 2 — Rubric

### 1. Architecture / Layer Purity

**What good looks like:**
The reducer (`apply()`) is a pure function: same event in → same state out, every time, no exceptions. All I/O — LLM calls, file reads, database writes, channel sends — happens in `bus_commands.rs` behind trait interfaces. The UI reads from `ArchonState` and emits events; it never owns domain truth.

**Why it matters here:**
OMEN is designed for LLM self-modification. Pure state transitions are the one thing an LLM can reason about without executing the code. If the reducer leaks side effects, replay breaks, tests become brittle, and self-modification patches become unpredictable.

**What to flag:**
- Any `async` in `apply()` or calls to channels, file I/O, or external services
- State stored in `App` fields that should be in `ArchonState` (in-progress migration per ADR 0001)
- Direct instantiation of concrete types (e.g., `LmStudioClient::new()`) outside `CommandBus`

**What NOT to flag:**
- `bus_commands.rs` being large — it is intentionally the single side-effect gateway (ADR 0001). Flag size only if it exceeds ~60KB with no internal organization.
- App-level caches that are derived from `ArchonState` (not authoritative state) — these are rendering optimizations, not violations.

---

### 2. Module Size & Surgicality

**What good looks like:**
Each file has one clear concern. An LLM asked to modify a tool, a state field, or a test invariant can load exactly one file and make a localized change with minimal blast radius. Aim for files under 20KB; anything over 40KB without a documented reason is a smell.

**Why it matters here:**
"Surgical edits" is a first-class design goal (ADR 0005). A large file forces an LLM to hold more context, increases the chance of unintended changes, and makes diffs harder to review.

**What to flag:**
- New source files over 20KB without rationale
- `bus_commands.rs` growing past ~50KB — consider splitting by command category (agent, session, model) into sub-modules with a thin `mod.rs` router, mirroring the test decomposition
- Multiple tools defined in one file

**What NOT to flag:**
- `app.rs` (currently ~55KB / ~1280 lines, down from ~163KB pre-ADR 0008) — ongoing
  modularization tracked in ADR 0008. Note size if it grows; do not treat current
  size as a new finding.
- `src/ui/render.rs` — now a thin module re-export; rendering logic lives in
  `src/ui/render/` subdirectory. Flag new files there that exceed 20KB.
- `bus_commands.rs` at its current size (~41KB) — it's at the boundary, monitored, and intentional.

---

### 3. Naming Conventions

**What good looks like:**
Events are past-tense facts (`ToolCallCompleted`, `ModelLoaded`). Commands are imperative intent (`StartChat`, `LoadModel`). State fields are snake_case descriptors. Identifier types use newtypes to prevent mix-ups at compiler level.

**Why it matters here:**
OMEN's event-sourcing model depends on events reading as facts. An LLM generating or interpreting events needs consistent semantics to reason correctly about replay. Newtyped IDs prevent `session_id` being passed where `model_id` is expected — a class of error that's invisible to an LLM reading only a function signature.

**What to flag:**
- Event variants that read as actions rather than facts (`OnMessage`, `HandleTool`)
- Command variants that read as facts (`ChatWasStarted`)
- New string-typed IDs that cross module boundaries (storage boundary is acceptable; passing raw strings between `CommandBus` and `ArchonState` is not)
- Inconsistent casing within an enum

**What NOT to flag:**
- Internal local variables and temporaries — naming conventions apply to public API surfaces and domain types, not every binding.

---

### 4. Documentation Currency

**What good looks like:**
`README.md` file map reflects the current module layout. ADRs describe the system as it is, not just as it was planned. Config keys that an operator needs to set are in the config table in `Markdown_Files/USER_GUIDE.md`. New major tools appear in a central catalog (when `standards/TOOLS.md` exists).

**Why it matters here:**
An LLM starting a new session reads `README.md` to orient itself. A stale file map means it will miss modules entirely (e.g., `context_pipeline.rs` was absent post-Phase 4). This directly degrades the quality of LLM-assisted work.

**What to flag:**
- New `src/app_core/` modules not in `README.md` file map
- New config keys not in `Markdown_Files/USER_GUIDE.md` config table
- An ADR whose "implementation notes" section describes planned work that shipped months ago without an update
- `FPC_DOCUMENTATION_INGESTION.md` — if the capability generalizes beyond FPC, the framing should reflect that

**What NOT to flag:**
- `PAPERS_USED_AND_CONSIDERED.md` being incomplete — it's a best-effort index, not a hard requirement.
- `CODE_SOURCES.md` not listing every dependency — only ported/adapted code needs attribution there.

---

### 5. Test Organization

**What good looks like:**
Test files live in `*_tests/` directories adjacent to the code they test. Each file covers one concern and is named for that concern (`tool_batch_order.rs`, `streaming.rs`). Shared fixtures live in `support.rs`. Guardrail tests assert load-bearing invariants (reducer purity, tool call bracketing, batch persistence).

**Why it matters here:**
One-concern-per-test-file means an LLM modifying a tool's behavior can run exactly the right tests without understanding the full suite. Guardrail tests act as a safety net for self-modification — they catch regressions that an LLM might introduce by reasoning about code incorrectly.

**What to flag:**
- Tests for `bus_commands.rs` placed inside the implementation file rather than in `bus_commands_tests/`
- A new invariant (e.g., "tool calls always bracketed by start/complete events") without a corresponding guardrail test
- Test fixtures duplicated across multiple test files instead of consolidated in `support.rs`

**What NOT to flag:**
- Small unit tests on pure functions (`apply()`) placed inline — these are fine since the reducer is already the simplest unit.

---

### 6. LLM Ergonomics

**What good looks like:**
A new LLM session can: (a) orient itself by reading `README.md`, (b) find the right tool by scanning `src/agent/tools/`, (c) understand what state exists by reading `app_core/state/`, (d) understand what effects exist by reading `bus_commands.rs`. No hidden state, no surprise side channels.

**Why it matters here:**
OMEN's primary goal is safe LLM self-modification. Every ergonomic improvement reduces the probability of an LLM making a wrong patch because it couldn't find or understand the relevant code.

**What to flag:**
- Tool description strings that are vague or inaccurate (the LLM uses these to decide which tool to call)
- State stored outside `ArchonState` that an LLM modifying behavior would need to know about
- A new subsystem with no corresponding entry in `README.md` or an ADR
- Absence of a master tool catalog (currently a gap — `standards/TOOLS.md` does not yet exist)

**What NOT to flag:**
- Rendering logic in `app.rs` / `render.rs` being complex — this is visual presentation, not domain logic; LLMs rarely need to modify it surgically.

---

### 7. Clutter

**What good looks like:**
The root directory contains only active, relevant documents. Working notes either ship as ADRs or get deleted. `ADR_AUX_*.md` files are either actively being promoted or represent completed quick-capture decisions.

**Why it matters here:**
An LLM scanning the project for context will read filenames and infer relevance. Stale `UPDATE_*.md` files look like active work items. Orphaned planning docs create false signals about what is in-progress.

**What to flag:**
- `UPDATE_*.md` files at the root where the associated refactoring is complete
- Planning docs that duplicate content now captured in ADRs
- `ADR_AUX_*.md` files that have been fully absorbed into the main ADR series but not deleted

**What NOT to flag:**
- `IDEAS.txt` — informal scratch space, expected to be noisy.
- `TODO_OTHER.md` — active working list, expected to change.
- `IMPLEMENTED_TODOS/` directory — archive, not clutter.

---

## Conventions Reference

The following are **intentional design choices**. Do not flag them as issues without new evidence they are causing problems.

| Convention | Rationale |
|---|---|
| `ADR_AUX_*.md` naming | Quick-capture ADRs for immediate needs; promoted to main series when stable. The `AUX` prefix marks them as not yet canonical. |
| `bus_commands.rs` as single gateway | All side effects in one file makes the effect surface auditable and testable. ADR 0001. |
| `README.md` vs `USER_GUIDE.md` | `README.md` (root) = architecture audience. `Markdown_Files/USER_GUIDE.md` = operator/user audience. Intentional split. |
| `app.rs` monolith | Known debt. Phase 5 target. Do not block work on it; do note size in reviews. |
| Pure `apply()` with no async | Reducer purity is load-bearing for replay and testability. Never add side effects here. |
| `UPDATE_*.md` in root | Active refactoring notes. Only flag as clutter if the associated work is provably complete. |
