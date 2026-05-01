# Selfmod Failure Audit - April 19, 2026

## Scope

This review focuses only on the self-modification failure modes observed in the recent OMEN audit and session logs under `~/.config/omen`.

It intentionally excludes broader behavioral issues such as sycophancy, persona drift, or general response quality except where they directly affected the selfmod workflow.

Primary sources:

- `/home/omen/.config/omen/health/audit.jsonl`
- `/home/omen/.config/omen/error.log`
- `/home/omen/.config/omen/logs/session_729a1666-5db6-4c59-80c3-b60e11c1d44b_20260419_002205.md`
- `/home/omen/.config/omen/logs/session_5efd940a-62b6-4735-a37d-36fbcd712010_20260418_222245.md`

## Executive Summary

The selfmod failures show a mismatch between policy, tool exposure, schema recoverability, and model capability.

The runtime correctly blocked many unsafe direct edits and rolled back failed validations. However, the model was repeatedly allowed to attempt tools that policy would reject, was not given a robust enough repair path after malformed `selfmod_plan` calls, and eventually fell into a long repetitive generation during recovery from selfmod schema failures.

The `mountains_of_knowledge` incident appears in the audit stream as split tokens rather than a contiguous raw string. Reconstructing `MessageChunk` events shows one long assistant turn in session `642d774c-28ef-466f-a63e-705f81be8bd5`:

- Start: `2026-04-18T22:41:41Z`
- Stop: `2026-04-18T23:03:27Z`
- Audit lines: approximately `209242` to `226329`
- Reconstructed output length: `44,550` characters
- Reconstructed repetitions: `1,454` occurrences of `mountains_of_knowledge`
- Stop reason: normal `stop`, not a runtime error

The user remembered this as `mountains_of_knowlege!`; the audit reconstruction shows the repeated token sequence as `_mountains_of_knowledge_!`.

## Model Attribution Gap

The audit can prove that the runaway stream overlapped with `google/gemma-4-26b-a4b` being loaded, but it cannot prove which model served the stream.

Observed timeline:

- At the beginning of the incident, model inventory still showed `google/gemma-4-e4b` loaded.
- During the long runaway, inventory flipped and showed `google/gemma-4-26b-a4b` loaded for much of the incident window.
- `ConfigChanged` events still reported `llm.model = google/gemma-4-e4b`.
- `MessageChunk`, `MessageStop`, and `PromptAssemblyCompleted` do not include a definitive served-model field.

Conclusion: model inventory is insufficient for postmortem attribution. The runtime needs to log the model id used for each actual generation request.

## Failure Modes

### 1. Direct Edit Tools Were Still Attempted Under Selfmod Gating

Multiple turns attempted `write_file` or `search_replace` while selfmod gating was active. These calls were then rejected at execution time with:

```text
Self-modification gating is enabled for agent edits. Use `selfmod_plan` + `selfmod_apply` instead...
```

Examples:

- `write_file` rejected in `session_729a...` when attempting to edit `src/main.rs`.
- `search_replace` rejected in the same session when attempting to edit `src/config.rs`.
- Additional rejected direct edits appear in `error.log` and audit entries around `2026-04-18T22:19Z` and `2026-04-18T23:10Z`.

This is a tool exposure problem. If the policy layer knows direct edits are forbidden in that context, those tools should not remain visible as viable options.

### 2. `selfmod_plan` Schema Was Too Easy to Misuse

The model repeatedly produced malformed `selfmod_plan` calls. Observed errors include:

- `Missing intent`
- `Each change requires path`
- malformed nesting of `search_replace_blocks`
- `replace` represented with the wrong shape
- path attached inside a nested block rather than on each change

The immediate precursor to the runaway stream was:

```text
selfmod_plan -> Error: Missing intent
```

The model then attempted to explain the missing intent and recover. During that recovery turn it eventually fell into the repeated `_mountains_of_knowledge_!` loop.

### 3. Search/Replace Matching Created a Retry Loop

In `session_729a...`, the model repeatedly tried to modify `src/config.rs` and failed with:

```text
src/config.rs: block[0]: search text not found in file.
Copy the text exactly from read_file output, including indentation.
```

The model then reread `src/config.rs` repeatedly until the runtime blocked further reads:

```text
BLOCKED: You've read src/config.rs 4 times this turn with no changes. Stop re-reading and take action.
```

This shows a brittle interaction:

- The tool requires exact search text.
- The model cannot reliably preserve exact whitespace/context.
- The error does not offer a machine-usable nearby match or candidate replacement anchor.
- The loop detector catches repeated reads, but not repeated failed plan construction.

### 4. Failed Surgical Edits Escalated Toward Full-File Rewrite

After repeated search/replace failures, the model proposed reconstructing and overwriting `src/config.rs`.

This is the wrong fallback. It converts a small structural change into a high-risk full-file rewrite, especially when the model has already demonstrated unstable file-context handling.

The runtime blocked the direct `write_file` attempt, which prevented damage. The behavior still indicates the selfmod workflow needs an explicit "do not escalate to full rewrite" guard for core source files unless the user explicitly requests it and the full file was freshly read.

### 5. `selfmod_apply` Rollbacks Were Protective but Not Actionable Enough

Several plans were successfully created and then rejected by validation.

Examples:

- Plan `6def4ec5-1b88-457c-b89f-29eddb444f6e` rolled back because `cargo test` failed with a missing `provider` field in `LlmConfig`.
- Plan `1ae8cc72-611f-4954-9956-feca30ac7736` failed under `git_worktree` first because the repo was dirty, then later failed validation in the worktree.
- Plan `01f7a9c4-8152-44df-9e11-f5be663e2ea1` created `DOCUMENTATION/ADR-0016.md`, then failed validation and rolled back.

Rollback behavior is good. The failure recovery was weak. The model often received a broad validation failure and then drifted into retries or unrelated recovery behavior instead of extracting the first actionable compiler/test error.

### 6. Nonexistent Tools Appeared During Recovery

The model called `search_files`, which returned:

```text
Unknown tool: search_files
```

This happened twice near `2026-04-18T23:10Z`.

That suggests the model was relying on prior tool knowledge rather than the currently exposed schema, or the tool prompt was not sufficiently constraining available tools during selfmod recovery.

### 7. Runaway Generation Was Not Classified as Runaway

The long `_mountains_of_knowledge_!` stream ended with normal `stop`.

There was no automatic detection that a repeated normalized phrase had dominated the output for more than a small threshold. This allowed the incident to consume time, audit space, and session coherence without a structured failure event.

## Likely Root Cause

The core issue is not one bad tool call. It is a system-level mismatch:

1. The router and prompt allow the model to attempt direct edit tools.
2. The policy layer rejects those tools only after the call is made.
3. The model is expected to switch to `selfmod_plan`, but the schema is complex and unforgiving.
4. Failed `selfmod_plan` calls return textual errors, not structured repair instructions.
5. Repeated search/replace failures provide no nearest-match recovery path.
6. Validation rollbacks are safe but do not reliably produce a compact next action.
7. Streaming has no repetition breaker.

Local models, especially during model-switch tests, are likely to amplify this mismatch.

## Recommendations

### 1. Log the Actual Served Model Per Generation

Add a model id to every generation lifecycle event:

- `PromptAssemblyCompleted`
- `MessageChunk`
- `MessageStop`
- `ToolCallsProposed`
- `AgentTurnComplete`

The value should be the actual model sent to the backend request, not merely the configured model or model inventory state.

### 2. Hide Direct Edit Tools When Selfmod Gating Is Active

When selfmod gating is active, remove these tools from the schema entirely:

- `write_file`
- `search_replace`
- any other direct source-modifying tool

Do not rely only on runtime rejection.

### 3. Add Structured Repair for `selfmod_plan`

Treat malformed `selfmod_plan` calls like repairable tool-argument errors. Common repairs should include:

- top-level `intent` missing
- `changes[].path` missing
- `path` nested under `search_replace_blocks`
- `replace` incorrectly shaped
- `search_replace_blocks` incorrectly shaped
- unknown fields such as `title` or `description` supplied in the wrong location

The repair prompt should be short, explicit, and generated from the tool schema.

### 4. Return Nearby Match Candidates on Search Text Failure

For `search_replace_blocks`, when exact search text is not found, return:

- nearest matching line range
- whitespace-normalized similarity candidate
- one or two suggested anchor snippets
- whether the file changed since the last read

This would convert a dead-end error into an actionable correction.

### 5. Forbid Full-File Rewrite Escalation by Default

A selfmod plan should reject full-file rewrites of source files unless:

- the user explicitly requested a rewrite, or
- the file is below a small size threshold, and
- the full file was freshly read in the same turn, and
- the plan includes a specific reason why a surgical edit is not viable.

### 6. Improve Validation Failure Summaries

`selfmod_apply` should return structured validation details:

```yaml
validation:
  command: cargo test
  status: failed
  first_error_file: src/...
  first_error_line: 123
  first_error_code: E0063
  first_error_summary: missing field `provider` in initializer of `LlmConfig`
  retry_hint: update test initializer to include provider
```

This gives the model a concrete next action rather than a broad rollback message.

### 7. Add Repetition Breaker for Streaming Output

Normalize streamed chunks into text and detect repeated n-grams. If a phrase repeats more than a threshold, cancel the stream and emit:

```text
RunawayGenerationDetected
```

The event should include:

- session id
- served model id
- repeated phrase
- repeat count
- elapsed time
- output character count

### 8. Add Selfmod Attempt Budgeting

Within one turn, cap repeated failures by failure signature:

- `Missing intent`
- `Each change requires path`
- `search text not found`
- direct-edit gating rejection
- unknown tool

After N repeats, stop tool use and provide a concise failure report instead of continuing.

## Priority Fix List

1. Add served-model logging to generation events.
2. Remove direct edit tools from the schema when selfmod gating is active.
3. Add `selfmod_plan` argument repair.
4. Add streaming repetition detection.
5. Improve search/replace mismatch recovery.
6. Add structured validation summaries.
7. Add same-turn failure budgeting for selfmod loops.

## Final Assessment

The selfmod safety mechanisms prevented direct damage: unsafe writes were blocked and failed validation was rolled back.

The failure is in recovery quality. The model was repeatedly placed in a state where it could see tools it could not use, had to satisfy a strict schema it did not reliably understand, and received errors that were technically correct but not sufficiently actionable. Under `gemma-4-26b-a4b` model-switch testing, that recovery path appears to have degraded into the long `_mountains_of_knowledge_!` repetition.

The system needs stronger coupling between policy, exposed tool schema, structured repair, validation feedback, and runaway-output detection.
