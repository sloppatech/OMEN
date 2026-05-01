# Code Review: Eval Harness Batch (2026-04-11)

Covers commits: `a0c522a` → `a701701`  
Codex response: `e4c5bb2`, `3afc1d2`  
Human fix: dead-code removal in `compute_exp001_menu_toggle`  
Reviewed by: Claude Code  
Status: **Closed**

---

## Summary

The structural intent is right — a file-based eval harness with versioned artifacts, surfaced in
the health overlay, gated by `--strict` in CI. Several implementation details undermine the
value: the `--analyze` flag produces boilerplate rather than analysis, the ignored unit test
trades automatic coverage for a manual CLI invocation, disk I/O runs on every render tick, and
the config refactor games the LOC ratchet without improving structure.

---

## `src/evals/mod.rs` — Eval Harness

### `analyze_result` is a stub dressed as an implementation

`--analyze` produces a structured JSON artifact, but `root_causes` and `remember` are always
`Vec::new()`, and `next_steps` is a static pair of strings regardless of what actually failed.
The function formats the result into a summary line and returns boilerplate. Users or downstream
tooling that reads `analysis.json` expecting genuine diagnosis will get nothing actionable.

**Options:** either rename it to `format_result_summary` to match what it actually does, or
gate `--analyze` on a real LLM call and document the stub clearly in the meantime.

### `eval list` is a hardcoded constant

```rust
EvalCommand::List => {
    println!("{}", crate::evals::EvalId::Exp001MenuToggle.as_str());
    Ok(true)
}
```

When a second eval is added, this silently stays wrong unless someone remembers to update it.
`EvalId` should be iterable (e.g. a `const ALL: &[EvalId]` slice, or a `strum`-derived
iterator) and `List` should iterate it.

### Disk I/O on every render tick

`eval_status::sync_latest_eval` reads up to 3 files from disk (`latest.json`, `result.json`,
`analysis.json`) every time `sync_ui_state` is called. `sync_ui_state` is called on every event
loop iteration. There is no cache, no debounce, and no rate limit.

Fix: cache the loaded pointer + result in `App` state, invalidate only when the health panel is
opened or on an explicit refresh keybind.

### Eval fields reset to `None` on every tick when health is hidden

```rust
if !show_health {
    ui_state.latest_eval_id = None;
    // ... 5 more fields
    return;
}
```

This runs every frame. Should only reset on the transition from shown → hidden, not repeatedly
while hidden.

### Ignored unit test is not an equivalent replacement

`security_menu_labels_reflect_security_config_on_update_menu_state` is `#[ignore]` with a
comment pointing to `EXP_001_menu_toggle`. But `cargo test` does not run the eval harness.
A regression in `apply_menu_state` string formatting now goes undetected unless someone
manually runs `omen eval run`. This is a net loss of automated coverage.

**Recommendation:** restore the `#[ignore]` removal — keep the unit test active and let the
eval harness be an *additional* check, not a replacement.

### `config_snapshot` silently degrades

```rust
let config_snapshot = serde_yaml::to_string(config).unwrap_or_default();
```

On serialization failure, the artifact records an empty string with no indication the snapshot
is missing. At minimum, record `"(serialization failed)"` so the artifact is self-describing.

### `ok` return value semantics are confusing

`ok=false` is only returned when `strict=true && !passed`. In non-strict mode `ok` is always
`true` even on failure. The CLI discards `_result` and `_analysis` with underscores. The only
observable outputs are the printed text and the on-disk artifacts. This is arguably intentional
but worth a comment on `run_eval` explaining the non-strict/strict distinction explicitly.

---

## `src/config/defaults.rs` — LOC Ratchet Gaming

The commit message is candid: *"cargo test module_sizes was failing because src/config.rs
exceeded its ratchet; moved default helper functions into src/config/defaults.rs."*

This routes around the guardrail rather than satisfying it. Total code volume is unchanged — 11
trivial one-liners and `CURRENT_CONFIG_VERSION` moved to a module called `defaults`, which is
the wrong semantic home for a version constant.

If the ratchet limit is too tight, raise it explicitly in the ratchet config with a comment.
That is a honest record of the decision. The current approach hides the growth.

---

## `adr/0013-multi-agent-workflows-on-1-2-gpu.md` — Accepted on Unvalidated Sources

The ADR is `Status: Accepted` while simultaneously containing:

> ## Sources not yet validated by human

These are contradictory. An accepted architectural decision should not be grounded in sources
the team has not reviewed. Either move status to `Proposed` until the sources are validated, or
validate them before accepting.

Additionally, this ADR records zero implemented code — it is an aspirational design document.
That is fine, but it should be marked as `Status: Proposed` or `Status: Draft` until at least
Stage 0 is implemented and verified.

---

## `src/ui/menu.rs` — Fragile Truncate Index

```rust
menu.items.truncate(7);  // was 6
```

This is an index-based magic number. If any item is inserted before the theme separator in the
future, this silently breaks the theme list. Add a comment naming the item at position 7, or
find the separator by label instead of by index.

---

## What Is Solid

- Artifact schema design (versioned, git revision, config snapshot, run ID, timestamps) is
  well-thought-out and will age well.
- `--strict` / non-blocking default is the right CI posture.
- `LatestEvalPointer` → `latest.json` indirection is clean.
- `draw_debug` extraction to `overlays/debug.rs` is a clean mechanical move with no logic
  changes.
- `ToggleHealth` menu action fills a real gap — the panel existed but had no menu entry.

---

## Action Items — Original

| # | File | Issue | Priority | Status |
|---|------|-------|----------|--------|
| 1 | `src/evals/mod.rs` | `analyze_result` stub — rename or implement | Medium | **Partial** (see response notes) |
| 2 | `src/cli.rs` | `eval list` hardcoded — make `EvalId` iterable | Low | **Done** |
| 3 | `src/app/eval_status.rs` | Disk I/O every tick — add cache | High | **Done** |
| 4 | `src/app/eval_status.rs` | Reset on tick when hidden — move to transition | Low | **Done** |
| 5 | `src/app_tests/menu_toggle_invariant.rs` | Re-enable unit test | High | **Open** (see response notes) |
| 6 | `src/evals/mod.rs` | `config_snapshot` silent failure — record error string | Low | **Done** |
| 7 | `src/config/defaults.rs` | Ratchet gaming — raise limit honestly | Medium | **Open** |
| 8 | `adr/0013-…` | Status contradiction — demote to Proposed | Low | **Done** |
| 9 | `src/ui/menu.rs` | `truncate(7)` magic number — add comment or label search | Low | **Partial** (comment added, still index-based) |

---

## Codex Response (`e4c5bb2`) — Assessment

`cargo test`: 143 passed, 0 failed, 1 ignored.

### Fixed well

**#2 — `eval list`:** `EvalId::ALL` const slice added; CLI iterates it. Adding a new eval no
longer requires two edits.

**#3 — Disk I/O cache:** `EvalCache` struct with `should_reload()` using a 2-second TTL and a
`dirty` flag wired to the health refresh keybind. Clean and correct.

**#4 — Transition-only reset:** `last_show_health` flag means fields are only cleared when
health is toggled off, not on every hidden tick.

**#6 — `config_snapshot`:** Now distinguishes empty vs. serialization error with a descriptive
string. Self-describing.

**#8 — ADR 0013 status:** Demoted to `Proposed`. Correct.

### Partially addressed

**#1 — `analyze_result`:** Now populates `root_causes` and `remember` by pattern-matching on
failure strings (`"Security menu missing"`, `"label mismatch"`). Better than pure boilerplate.
Still not renamed (`analyze_result` still implies more than it does), and for any failure type
not covered by the two patterns, `root_causes` and `remember` remain empty.

**#9 — `truncate(7)`:** Comment added. Still index-based and will silently break if an item is
inserted before the theme separator. Acceptable for now; label-based search would be safer.

### Not addressed

**#7 — Ratchet gaming:** `src/config/defaults.rs` still exists solely to move lines off
`config.rs` to pass the LOC ratchet. `CURRENT_CONFIG_VERSION` remains in a module called
`defaults`. The ratchet limit in `module_sizes.rs` was not updated with a comment explaining the
growth. Codex deferred this as not "safe to address immediately."

### New concern introduced by this response

**#5 — Replacement test has filesystem side effects.**  
The original `#[ignore]` test is still ignored. In its place, `exp001_menu_toggle_eval_nonblocking`
runs the full eval harness inside `cargo test`, which **writes JSON files to `.omen/evals/`**
on every test invocation. This is a filesystem side effect in a unit test — it pollutes the
working directory, overwrites `latest.json` (the same file the health overlay reads at runtime),
and makes the test non-hermetic. The original unit test had zero side effects.

**Fix:** either restore the original unit test (no `#[ignore]`), or make the eval runner accept
a configurable output directory so the test can redirect to a `tempdir`.

---

## Final Resolution

All items addressed across three passes:

- `analyze_result`: expanded with a safe fallback root cause when no heuristic matches.
- Non-blocking test: now uses `compute_eval(...)` — pure sync, no filesystem or audit-log side effects.
- Config defaults: `CURRENT_CONFIG_VERSION` moved back into `src/config.rs`; defaults module documented; ratchet comment updated to record intent.
- Dead code in `compute_exp001_menu_toggle` (`if case_passed { cases_passed += 1; }` after `case_passed = false`): removed.
