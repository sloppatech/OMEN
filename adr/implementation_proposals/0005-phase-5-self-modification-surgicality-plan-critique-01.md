# Critique 01 — ADR 0005 Implementation Proposal: Self-Modification Surgicality Plan

- Status: Critique (2026.04.09)
- Author: review pass
- Target: `adr/implementation_proposals/0005-phase-5-self-modification-surgicality-plan.md`

---

## What the plan gets right

- **Sequencing is correct.** A → B → C/D → E is the right order. Guardrails before splits, enforcement before UX.
- **Backend-first enforcement (C/D).** Putting the gate in ToolPolicy/CommandBus rather than TUI-only is the right call — TUI-only gates can be bypassed by non-TUI entrypoints.
- **Conservative ADR 0006 scope.** "Hooks only, no full loop" is appropriately restrained.
- **B's acceptance criterion is concrete and machine-checkable.** `rg "crate::app::" src/app_core` = 0 is exact.

---

## Issues: Critical (must resolve before execution)

**1. Epoch state location is unspecified.**
C/D introduce session-scoped epoch state (dirty flag, intent hash, validation result). The proposal doesn't say where this lives. Options: a new field on `ArchonState`, a separate `SelfModEpoch` struct owned by `ArchonState`, or somewhere in `CommandBus`. This is the most load-bearing design question — it determines testability and replay semantics. The plan cannot be implemented without resolving it.

**2. `tool_policy.rs` integration is not specified.**
Section C says "ToolPolicy/CommandBus denies repo-mutating tools without intent plan" but `tool_policy.rs` already exists. The plan doesn't say: does this extend an existing `ToolPolicy` variant? Add a new gate kind? The enforcement mechanism is the most critical piece and it's left implicit.

**3. Validation epoch closure semantics are absent.**
The plan says "validation result is persisted as event + artifact" but doesn't say: does the epoch close on a *failing* `cargo test`? Or only on a passing run? If it closes on failure, the agent is unblocked to make more changes despite broken tests — that seems wrong. If it doesn't close on failure, what's the state? This needs to be explicit.

**4. `app.rs` split (E) is dangerously unscoped.**
`app.rs` is ~163KB (per the critique framework's own notes). "Split `src/app.rs` into `src/app/*` modules" is a multi-week refactor with high regression risk, listed alongside `render.rs` (~72KB) as if they're similar operations. For Phase 5, this should be either: (a) explicitly descoped — leave `app.rs` for Phase 6, (b) scoped to a specific extractable slice only (e.g., just `key_router`), or (c) broken out as its own sub-phase with its own acceptance criteria. Currently it's a grenade with the pin listed as "do it after D."

---

## Issues: Significant (should resolve before execution)

**5. Intent plan schema has a fragile required field.**
`impact_set: { files: string[], notes: string }` requires the agent to *pre-declare* which files it will touch. This is inverted from how edits actually work — the agent often doesn't know the complete impact set before acting. If the field is required, agents will either hallucinate it or be blocked. Consider: make `impact_set` advisory and auto-populate it post-hoc from tool outputs (which already know which files were touched). Or if pre-declaration is the point (forcing deliberateness), say so explicitly and cap it at `files: string[]` without requiring exhaustiveness.

**6. A2 guardrail test conflates with C production enforcement.**
Section A says "add tests that fail if repo-mutating tools execute without a recorded intent plan." But this can only be an *integration test* that exercises the ToolPolicy path — not a static check. Meanwhile, C is the *actual* enforcement mechanism. The proposal reads like A2 is the enforcement and C is just formalizing it, when in reality C must exist before A2 can test anything. Reframe A2 as: "integration test that asserts ToolPolicy rejects the call once C is implemented" and note it can only pass after C ships.

**7. Dirty epoch + skip validation produces a confusing state.**
The plan says: skip → `ValidationSkipped` recorded → further repo-mutating tools blocked. But this means the only exit from skip-blocked state is running a validation. That's fine, but the plan doesn't say this. And does the block carry across sessions (persisted) or only within the current session? Needs one more sentence.

**8. Section C and F use different persistence framings without confirming they're the same.**
C says "persist as a hash-addressed artifact (JSON + human-readable summary)." F says "persist structured records (JSON artifacts + events)." These should both use the existing audit/artifact infrastructure. Confirm they do — or if they're different stores, explain why.

---

## Issues: Minor (improvements, not blockers)

**9. Intent plan schema has 8 required fields.**
That's a lot of friction for every self-mod session. `why_now`, `non_goals`, and `notes_for_reviewer` could reasonably be optional without losing auditability. The load-bearing required fields are: `goal`, `impact_set`, `risk_level`, `validation`, `rollback_plan`.

**10. No ADR update trigger.**
The plan should note: when A–F land, ADR 0005 status moves from Draft → Accepted and gets implementation notes. Currently there's no handoff described.

**11. `render.rs` split (E) is much lower risk than `app.rs` split.**
The proposal lists them together. They should be separate items with separate acceptance criteria — `render.rs` → `render/{panes,overlays}` is a mechanical module split. `app.rs` is not.

---

## Suggested resolutions (for convergence)

| Issue | Suggested resolution |
|-------|---------------------|
| Epoch state location | Commit to: `ArchonState` owns a `SelfModEpoch` struct (or `Option<SelfModEpoch>`). Add it to the proposal explicitly. |
| `tool_policy.rs` | Add a subsection: "extend `ToolPolicy` with `SelfModGate` — checked before any tool in the `repo/` namespace." |
| Epoch closure on failure | Decide: epoch remains dirty until `cargo test` passes OR explicit `AbandonEpoch` tool call. State this explicitly. |
| `app.rs` split scope | Descope to "extract only `key_router` in Phase 5; full `app.rs` decomposition → Phase 6." |
| `impact_set` | Make advisory. Auto-populate from tool outputs. Remove from required schema fields. |
| A2 guardrail timing | Note A2 depends on C; it's an integration test stub that asserts enforcement once C ships. |

---

## ADR 0006 implications

The proposal's F section is minimal and appropriate. One addition worth making explicit: the structured records from C/D should include `code_revision` (git commit hash at epoch start). Without it, ADR 0006's "replayable experiments" requirement (§1: "replayable: inputs + config snapshot + **code revision**") cannot be met downstream.
