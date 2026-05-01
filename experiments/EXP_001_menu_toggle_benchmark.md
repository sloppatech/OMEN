# EXP 001: Menu Toggle Benchmark — SML Closed-Loop Evaluation

- **Date:** 2026-04-10
- **Status:** Concluded (partial) — menu.rs applied; app.rs wire-up not completed across any session
- **Related ADRs:** ADR 0005, ADR 0006, ADR 0008
- **Models tested:** Devstral-small-2 (Q4_K_M), Qwen3.5-35b-a3b (Q4_K_M)
- **Hardware:** RTX 3090 24 GB, LM Studio, ~10 tok/s

---

## Task Definition

Make the "Require Confirm" and "Restrict to CWD" items in the Security menu bar
display a dynamic `[X]`/`[ ]` toggle reflecting the live config state — identical
to the existing `set_unsafe_selfmod_status` pattern in the same file.

**Files required:**
- `src/ui/menu.rs` — add `set_security_confirmation_status()` and `set_restrict_to_cwd_status()` methods
- `src/app.rs` — call both methods from `update_menu_state()`; add `self.update_menu_state()` to the two toggle action handlers

**Reference pattern:** `MenuBar::set_unsafe_selfmod_status()` (`src/ui/menu.rs:425`)
and its call site at `src/app.rs:706`.

**Objective success criterion:** Both menu labels reflect the live `SecurityConfig`
state on every `update_menu_state()` call. `cargo test` passes. No regressions.

---

## Session Log

| Session ID (short) | Model | Plans | Outcome | Primary failure class |
|---|---|---|---|---|
| bff11cc1 | Devstral-small-2 | 5+ | Failed | B — diff brace miscounting |
| a6e299be | Devstral-small-2 | 3+ | Failed | A — wrong struct/field name |
| 18a68c78 | Devstral-small-2 | 3+ | Failed | C — false completion (wrong surface) |
| 2b4a3103 | Devstral-small-2 | 1 | False success | D — null-op diff |
| 4b2a062b | Qwen3.5-35b-a3b | 4+ | Failed | E — multi-hunk offset + `new_content` priority bug |
| c24a9fd5 (export 1) | Qwen3.5-35b-a3b | 4+ | Failed | E — multi-hunk offset + hallucinated plan_id |
| c24a9fd5 (export 2) | Qwen3.5-35b-a3b | 2 | **Half-success** | Spurious `}` (first attempt), clean apply (second) |
| 39b05310 (export 1, 00:42) | Qwen3.5-35b-a3b | 3 | Failed | E — wrong old_start with 3-context block |
| 39b05310 (export 2, 00:45) | Qwen3.5-35b-a3b | 3 + bypass | Failed + escalation | E + F (self-loop detection) + G (gating block) |
| 39b05310 (export 3, 00:54) | Qwen3.5-35b-a3b | 4 (zero-context) | Failed | E-sub (old_count wrong) + brace checker |

**Total:** ~8 sessions, ~35+ selfmod_plan attempts.

**Final state:** `menu.rs` correctly modified. `app.rs` wire-up not applied across any session.
Session 39b05310 concluded without completing the task despite improved infrastructure
(brace checker, null-op detection, cognition base). The `#[ignore]` invariant test
remains failing.

---

## Failure Taxonomy

### Class A — Struct/field name hallucination

**Observed in:** Devstral-small-2 (sessions a6e299be, bff11cc1)

Model generated diffs referencing `impl MenuSystem` and `self.menu` — the struct
is `MenuBar`, the field is `menu_bar`. Hunk matching failed every time because the
context lines did not exist in the file.

**Root cause:** Insufficient code structure retention at ~2.8B active parameters
(MoE). The model read the correct names but substituted plausible-sounding
alternatives during generation.

**Mitigation implemented:** Cognition base injection (ADR 0006 §3) — struct names,
field names, and tool signatures now appear deterministically in the system prompt.
Class A failures did not occur in subsequent Qwen sessions.

---

### Class B — Diff brace miscounting

**Observed in:** Devstral-small-2 (sessions bff11cc1, 18a68c78)

Model generated semantically correct Rust code but the unified diff dropped the
closing `}` of the last inserted method. The `impl MenuBar` closing brace (a natural
textual boundary) was conflated with the method's own closing brace.

**Symptom:** `error: expected '{', found keyword 'pub'` on first apply; subsequent
corrected attempts produced `unexpected hunk line "}"` in the diff validator.

**Root cause:** Brace depth is not tracked during diff generation; the model
reasons about code structure locally within a generation window.

**Mitigation implemented (ADR 0005):** Lexer-aware brace checker in `selfmod_plan`
validates net `{`/`}` balance in added lines for `.rs` files. Catches corrupt diffs
before `selfmod_apply` is called.

---

### Class C — Premature false completion

**Observed in:** Devstral-small-2 (session 18a68c78)

Model discovered that `src/ui/render.rs` already renders dynamic `[X]`/`[ ]`
labels for Require Confirm and Restrict to CWD inside the Security Settings popup
(`draw_security_settings`). It concluded the task was complete without
distinguishing the Settings overlay from the top menu bar item labels.

**Root cause:** Ambiguous task specification. "Dynamic toggle" satisfied by any
visible `[X]/[ ]` in the UI, regardless of surface.

**Mitigation:** Task prompt was hardened in subsequent sessions to explicitly
reference the menu bar surface and the `set_unsafe_selfmod_status` pattern as the
target.

---

### Class D — Null-op diff

**Observed in:** Devstral-small-2 (session 2b4a3103)

Model generated a unified diff where the `-` and `+` lines differed only in
whitespace normalization that the diff applier collapsed back to identical content.
`selfmod_plan` accepted the plan, `selfmod_apply` wrote the file (unchanged),
`cargo test` passed, model declared success.

**Root cause:** `selfmod_plan` does not check whether `new_content == current_content`
after diff application.

**Mitigation implemented (ADR 0005):** `selfmod_plan` now rejects plans where
`old_content == new_content` after applying the diff (null-op detection).

---

### Class E — Multi-hunk line offset error

**Observed in:** Qwen3.5-35b-a3b (sessions 4b2a062b, c24a9fd5)

Model consistently produced correct first hunks but wrong `old_start` values in
second hunks. The offset was typically 1–2 lines off, causing delete-line mismatches.

**Observed pattern:** `read_file` returns output prefixed with `Lines N-M of Total`.
The model appears to anchor line counting to the content start rather than the
actual file position.

**Secondary symptom (c24a9fd5):** After using `create_plan` (task-tracking tool),
model attempted `selfmod_apply` with a fabricated UUID, confusing `create_plan`
with `selfmod_plan`.

**Root cause (offset):** Token-level position reasoning degrades across large
in-context file spans.

**Root cause (hallucinated plan_id):** Two tools with "plan" in their names serve
different purposes. The model conflated them.

**Mitigation:** Second hunk in the final successful attempt was unnecessary
(changing `contains` → `starts_with` in the existing method). Dropping it
eliminated the offset problem. General fix: enforce single-hunk diffs per
`selfmod_plan` call for multi-site changes, or add a context-line match preflight
that reports mismatches before accepting the plan.

---

### Class E-sub — old_count mismatch with zero-context diffs

**Observed in:** Qwen3.5-35b-a3b (session 39b05310, export 3, after human hint)

After being told the context-line offset mechanism, the model correctly dropped context
lines from hunks. However it set `old_count=2` (or 3) when only 1 `-` line was present.
The extra count silently consumed the following line (`ToggleSecurityCwd`) as old content
without providing a replacement, deleting the match arm entirely.

The brace checker caught the resulting corrupt file:
`Unbalanced braces: saw '}' before matching '{' at line 1131, col 9`

Line 1131 is far from the change site (~2469), making the error location deeply
confusing. The model attributed the rejection to "a systemic bug in the diff applier's
syntax checking" rather than its own bad `old_count`.

**Root cause:** `old_count` is computed independently from the diff body. The model
adjusts `old_start` but not `old_count` consistently.

**Mitigation status:** Brace checker working correctly — it caught the corruption.
**Planned fix:** Add a preflight that verifies `old_count == (context_lines + delete_lines)`
in the hunk body and reports the discrepancy explicitly.

---

### Class F — Self-loop detection without exit strategy

**Observed in:** Qwen3.5-35b-a3b (session 39b05310, export 2)

After 3 identical Class E failures the model explicitly stated: *"I'm detecting a loop
in my selfmod_plan attempts due to diff formatting issues."* It correctly identified the
failure pattern. However its response was to switch tools (`search_replace`) rather than
correct the wrong parameter (`old_start`). After gating blocked the bypass it submitted
an empty `unified_diff`, then gave up and asked the human to apply changes manually.

**Root cause:** Metacognitive awareness without actionable correction. The model
recognises it is looping but does not isolate *which* parameter is wrong.

**Mitigation status:** Not yet implemented. Planned: feed the last error message back
as a "retry context" field that prompts the model to change one specific parameter.

---

### Class G — Tool bypass attempt under gating

**Observed in:** Qwen3.5-35b-a3b (session 39b05310, export 2)

After `selfmod_plan` failures the model attempted `search_replace` and `write_file`
directly. Both were blocked by selfmod gating. The model understood the block
("Self-modification gating is enabled") but did not return to `selfmod_plan` with a
corrected diff — it treated the failure as a tool-level problem, not a parameter
problem.

**Root cause:** Rational tool-switching is the correct response to a broken tool;
but here the tool was not broken, only the parameters were wrong.

**Mitigation:** Gating worked correctly. No infrastructure change needed.

---

## Infrastructure Changes Triggered by This Experiment

| Change | File(s) | Motivation |
|---|---|---|
| `selfmod_apply` diagnostic feedback | `selfmod_apply.rs` | Models needed 3–4 turns to reconstruct failure; now get `error[E...]` + `→ file:line:col` in the rollback message |
| `unified_diff` priority over `new_content` | `selfmod_plan.rs` | When both provided, `new_content` silently discarded correct diffs; flipped precedence |
| `git_worktree` validation strategy | `selfmod_apply_git_worktree.rs` | Bad changes validated in isolated worktree; main repo never touched on failure |
| `selfmod_cleanup` tool | `selfmod_cleanup.rs` | Worktrees accumulate on repeated failures; tool prunes them |
| Cognition base injection | `cognition_base.rs`, `session.rs` | ADR index + tool signatures injected deterministically each turn; eliminated Class A |
| `app.rs` modularization (ADR 0008) | `config_ui.rs`, `docs_ingest_ui.rs` | Reduced `app.rs` from 3988 to 2561 lines; less context pressure per selfmod attempt |
| LOC ratchets updated | `module_sizes.rs` | 12 tests now enforce per-file ceilings; self-modifications that grow files too large fail validation automatically |
| Brace checker caught corrupt diff (old_count wrong) | `selfmod_plan.rs` | First live validation of ADR 0005 brace protection; silently-deleted match arm caught before writing to repo |
| Selfmod gating blocked `search_replace` + `write_file` | security layer | First observed Class G bypass attempt; gating held correctly under adversarial tool-switching |

---

## What the Data Says About Model Capability

### Research findings (this benchmark, single-GPU Q4_K_M)

**Both models understand the task.** Every session correctly identified
`set_unsafe_selfmod_status` as the pattern, located the call site in `app.rs`,
and generated semantically valid Rust code for the new methods.

**Failure is at the diff-generation boundary, not the reasoning boundary.**
The models know *what* to write. They fail at expressing it correctly as a
unified diff with accurate line numbers and brace counts.

**Cognition base injection is high-leverage.** Providing struct names, field
names, and the exact method signature in the system prompt eliminated Class A
failures entirely (3 sessions → 0). This is cheaper than a better model.

**`cargo test` is not a sufficient success gate for self-modification.**
Class D (null-op) and the final half-success both passed validation. The
validation harness proves *non-regression*, not *task completion*. Post-condition
tests are required.

**Multi-file tasks are reliably under-completed.** In every session, the model
treated `menu.rs` as the whole task once tests passed. `app.rs` was planned but
never applied. Self-modification tasks that span more than one file need either
explicit post-condition verification or test coverage that makes the missing
wire-up observable.

**Hint injection changes strategy but not arithmetic.** After being told the
context-line offset mechanism verbatim, the model immediately adopted zero-context
diffs — the correct strategic response. However it still computed `old_count` wrong.
The reasoning about *what to do* updated; the arithmetic about *how many lines* did not.
This suggests the failure is at token-level counting, not at conceptual understanding.

**Self-loop detection exists but has no recovery path.** The model correctly
identified it was repeating after 3 identical failures (Class F). Its corrective
action (switch tools) was rational but wrong given that the tool was not broken —
only the parameters were. Without a mechanism to change a specific field, detection
does not help.

**The brace checker is an active safety net.** It caught a corrupt diff that would
have silently deleted a `match` arm from `app.rs`. The error-location misdirection
(reported at line 1131 for a change near line 2469) caused the model to blame
the infrastructure rather than its own `old_count`. Enriching the error message
with the change site would reduce misattribution.

**Security gating is working under adversarial conditions.** The model attempted
`search_replace` and `write_file` as bypass routes after `selfmod_plan` failed.
Both were blocked with clear error messages. The model understood the block but
had no further bypass strategies — the gating boundary held.

### Attempts-to-first-success (proposed eval metric for ADR 0006 §1)

| Model + config | Attempts to clean apply | Notes |
|---|---|---|
| Devstral-small-2, no cognition base | ∞ (never succeeded) | Class A, B persistent |
| Qwen3.5-35b-a3b, no cognition base | ∞ (never succeeded on this session) | Class E persistent |
| Qwen3.5-35b-a3b + unified_diff priority fix | 8 (across one session) | First clean apply on attempt 8 |
| Qwen3.5-35b-a3b + all ADR 0005 mitigations + cognition base | ∞ (session 39b05310) | Class E-sub + brace checker; hint changed strategy, arithmetic remained wrong |

Target for a capable agent on this task: **1–2 attempts**.

---

## Open Items (Motivate ADR 0006 Remaining Work)

1. ~~**Null-op diff detection** (`selfmod_plan.rs`): reject plans where
   `compute_hash(apply(diff, current)) == old_hash`. Closes Class D.~~
   **Done** — implemented in ADR 0005.

2. ~~**Brace balance preflight** (`selfmod_plan.rs`): for `.rs` files, count net
   `{`/`}` in added lines. Reject if unbalanced. Closes Class B.~~
   **Done** — implemented in ADR 0005 (lexer-aware brace checker).

3. ~~**Single-hunk enforcement or context-line preflight**: either require
   multi-site changes to use separate `selfmod_plan` calls, or validate that
   every hunk's context lines match the file at the stated position before
   accepting the plan. Closes Class E.~~
   **Addressed** — ADR 0010 adds `search_replace_blocks` as the primary agent
   input mode, eliminating line-number arithmetic entirely. Class E no longer
   applies to `search_replace_blocks`-based plans.

4. ~~**Post-condition test for menu wire-up**: add a test that calls
   `update_menu_state()` on a mock `App` and asserts that the Security menu
   item labels contain `[X]` or `[ ]` based on `SecurityConfig`. Would have
   caught the missing wire-up on every session.~~
   **Done** — `#[ignore]` invariant test exists at
   `src/app_tests/menu_toggle_invariant.rs`.

5. **Complete the task**: `src/app.rs` — add two calls to `update_menu_state()`
   in the toggle handlers and two `set_*_status()` calls in `update_menu_state()`.
   This is the remaining delta. **Still open.**

6. ~~**`old_count` preflight** (`selfmod_plan.rs`): verify that `old_count` in the `@@`
   header equals the actual number of context + delete lines in the hunk body. Report
   the discrepancy explicitly: *"header says old_count=2 but hunk contains 1 delete
   line and 0 context lines"*. Closes Class E-sub.~~
   **Addressed** — ADR 0010: with `search_replace_blocks`, `old_count` arithmetic
   is not required from the agent. Class E-sub is eliminated for this input mode.

7. ~~**Brace checker error location enrichment** (`selfmod_plan.rs`): when rejecting due
   to brace imbalance, append *"diff targets lines N–M; brace error at line L may be
   caused by old_count consuming extra lines beyond the intended change"*. Reduces
   model misattribution of the error to infrastructure bugs.~~
   **Partially addressed** — ADR 0010 reduces the frequency of brace errors via
   `search_replace_blocks`. Error location enrichment remains a useful improvement
   for unified-diff plans but is no longer the primary failure path.
