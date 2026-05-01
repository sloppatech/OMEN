<!-- OMEN: do not delete or modify this file unless explicitly instructed. -->
# ADR 0010: Search/Replace Interface for selfmod_plan

- Status: Implemented (2026.04.11)
- Owners: repo maintainers
- Related:
  - ADR 0005 (Phase 5 — Self-Modification Ergonomics)
  - EXP_001 (Menu Toggle Benchmark — failure taxonomy)

## Context

### The diff-generation bottleneck

Every Class E and Class E-sub failure in EXP_001 has the same root cause: the unified
diff format requires the model to supply accurate line numbers (`old_start`, `old_count`)
via arithmetic. The model consistently knows *what* to write but fails to express *where*
it is via line-number counting.

Observed failure pattern (session 39b05310):
- Model reads `src/app.rs` and correctly identifies the insertion point
- Model generates semantically correct Rust code
- Model sets `old_start=2468` when the correct value is `2469` — off by one
- Applier reads N context lines from line 2468, expects the first `-` delete at 2471
- File has a different match arm at 2471; delete mismatch → plan rejected
- Model retries with `old_start=2467` — same error, different offset
- After 3–4 identical failures, model detects the loop but cannot fix the arithmetic

After a human hint explaining the offset mechanism, the model switched to zero-context
diffs (correct strategic response) but then set `old_count=2` for a single-line delete,
silently consuming the next match arm and corrupting the file. The brace checker caught
the corruption, but the model misattributed the error to infrastructure.

**Conclusion:** unified diff is not a suitable primary interface for agent-originated
changes. The model needs an interface where it supplies text, not coordinates.

### The fix: search/replace blocks

Add `search_replace_blocks` as a first-class input mode to `selfmod_plan`. The model
provides exact before/after text blocks copied from `read_file` output; the tool finds
the location deterministically. No arithmetic. No off-by-one.

## Decision

### New `search_replace_blocks` parameter

Each change item in `selfmod_plan` now accepts a third input mode alongside `unified_diff`
and `new_content`:

```json
{
  "path": "src/app.rs",
  "search_replace_blocks": [
    {
      "search": "    MenuAction::ToggleSecurityConfirmation => {\n        self.config...\n    }",
      "replace": "    MenuAction::ToggleSecurityConfirmation => {\n        self.config...\n        self.update_menu_state();\n    }"
    }
  ]
}
```

### Priority ordering (unchanged for backward compat)

`unified_diff` > `search_replace_blocks` > `new_content`

- `unified_diff` remains valid for human-authored plans and is not deprecated.
- `search_replace_blocks` is the recommended path for agent-originated changes.
- `new_content` is reserved for new files and complete rewrites.

### Error semantics

The tool guarantees actionable errors for every failure mode:

| Failure | Error message |
|---|---|
| Search text not found | "search text not found in file. Copy verbatim from read_file output, including indentation." + first 120 chars of search |
| Search text matches multiple times | "search text is ambiguous — found N matches at lines [X, Y, Z]. Add more surrounding context." |
| Missing `search` or `replace` field | "block[N]: missing 'search' field" |
| Empty `search` | "block[N]: 'search' must not be empty" |

These are strictly more actionable than unified diff errors ("delete mismatch at line 2471").

### What is eliminated

- **Class E** (multi-hunk line offset): old_start arithmetic not required
- **Class E-sub** (old_count mismatch): old_count arithmetic not required
- **Class B** (brace miscounting in diff lines): model writes `replace` as a code block,
  not as `+`-prefixed diff lines — reduces but does not eliminate brace errors
  (brace check on `new_content` still applies)

### What is not changed

- Validation pipeline: brace check, null-op detection, impact analysis, cargo test — all unchanged
- Plan storage / selfmod_apply: operate on resolved `new_content`; no changes needed
- Gating: `search_replace_blocks` goes through `selfmod_plan`, not `write_file` — gating still applies
- No database schema changes

## Implementation

### Files added

- `src/agent/tools/selfmod/selfmod_search_replace.rs` — `apply_search_replace_blocks()`
  (included via `include!` in `selfmod_plan.rs`)

### Files modified

- `src/agent/tools/selfmod/selfmod_plan.rs`:
  - Schema: added `search_replace_blocks` property; updated `anyOf` to include it as first option
  - Resolution: added `search_replace_blocks` branch between `unified_diff` and `new_content`
  - Notes: reports "used search_replace_blocks (N block(s))" in plan output
- Line count: 617 lines (ratchet: 650)

### Verification

- `cargo build` — clean
- `cargo test` — 139 passed, 0 failed, 1 ignored (menu toggle invariant — expected)
- `cargo test module_sizes` — 34 tests, all green; selfmod_plan.rs at 617/650

## Consequences

### Positive

- Eliminates Class E and E-sub failure modes entirely
- Error messages are actionable and point to the correct fix
- No model retooling required — the interface is additive
- Backward compatible: existing unified_diff plans continue to work

### Negative / risks

- The model must copy `search` text exactly from `read_file` output. Whitespace
  normalization differences (CRLF vs LF, trailing spaces) will cause "not found" errors.
  Mitigation: error message explicitly instructs the model to copy verbatim.
- Multi-occurrence ambiguity requires the model to widen its search text. This is a
  one-shot recoverable error with actionable guidance — better than repeated offset retries.

## Success criteria

- `selfmod_plan` called with `search_replace_blocks` applies correctly in a live SML session
- Class E / E-sub failure classes no longer observed in subsequent EXP_001 follow-up sessions
- The EXP_001 objective can be validated via the non-blocking eval harness:
  `omen eval run EXP_001_menu_toggle` (rather than relying on a progress-blocking `cargo test` invariant)
