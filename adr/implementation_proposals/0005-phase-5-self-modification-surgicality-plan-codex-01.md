# Implementation Plan (Codex) — ADR 0005: Self‑Modification Ergonomics + “Surgicality” Hardening

- Status: Proposal (2026.04.09)
- Owner: repo maintainers
- Related:
  - `adr/0005-phase-5-self-modification-surgicality-and-llm-ergonomics.md`
  - `adr/0004-phase-4-graph-memory-and-context-pipeline.md`
  - `adr/implementation_proposals/0005-phase-5-self-modification-surgicality-plan.md` (earlier proposal)

This document captures a decision-complete implementation plan for Phase 5 based on the current repo state (Phase 4 GraphStore + context pipeline present) and the ADR 0005 goals.

## Summary

Phase 5 implementation proceeds in three parallel tracks:

1) **Layer purity**: remove `src/app_core/**` dependencies on UI shell types defined in `src/app.rs`.
2) **Self-mod workflow**: introduce a **test-gated** self-modification flow that is auditable and default-safe.
3) **LLM ergonomics guardrails**: add minimal tests/lints that prevent future regressions and keep autonomous edits localized.

Defaults locked for this plan:

- `app_core` may depend on `crate::ui::*`, but must not depend on `crate::app` / `src/app.rs`.
- Self-mod gating is **behind a config flag**: `selfmod.enabled=false` by default.
- Default validation is **targeted tests then full-suite fallback** (`cargo test` always available).
- Apply strategy implemented now: **in-place + rollback**; **git worktree** exists as a schema-stable stub.

## Key Changes

### 1) Layer purity: remove `app_core -> src/app.rs` type coupling

Current violations in repo state:

- `src/app_core/state/artifact.rs` imports `crate::app::Artifact`
- `src/app_core/state/tool.rs` imports `crate::app::ToolLogEntry`
- `src/app_core/render.rs` references `crate::app::Artifact` (via draw state)

Implementation:

- Move `Artifact` from `src/app.rs` into `src/ui/artifact.rs` and export via `src/ui/mod.rs`.
- Move `ToolLogEntry` from `src/app.rs` into `src/ui/tool_log.rs` and export via `src/ui/mod.rs`.
- Update imports and references:
  - `src/app_core/state/artifact.rs`: `crate::ui::artifact::Artifact`
  - `src/app_core/state/tool.rs`: `crate::ui::tool_log::ToolLogEntry`
  - `src/app_core/render.rs`: update any `crate::app::Artifact` references to `crate::ui::artifact::Artifact`
  - `src/app.rs`: import both from `crate::ui::*` and update local usages.

Acceptance:

- `rg "use crate::app::" src/app_core` returns zero matches.
- `cargo test` passes with no behavior changes expected in the TUI.

### 2) Self-mod workflow: plan → apply (test-gated, auditable)

Goal: Ensure autonomous repo mutations are (a) preceded by a human-readable intent, (b) impact-analyzed, and (c) validated before being accepted.

#### 2.1 Config

Add a new config section (default-off):

- `selfmod.enabled: bool` (default `false`)
- `selfmod.default_validation: "targeted_then_full" | "full_only"` (default `"targeted_then_full"`)
- `selfmod.apply_strategy_default: "inplace" | "git_worktree"` (default `"inplace"`)

#### 2.2 Storage (SQLite + Postgres), DB-backed inventory

Add `src/app_core/selfmod_inventory.rs` patterned after `src/app_core/scp_inventory.rs`, with:

- `selfmod_plans`
  - `plan_id TEXT PRIMARY KEY`
  - `session_id TEXT NOT NULL`
  - `created_at TEXT NOT NULL`
  - `scp_hash TEXT NOT NULL`
  - `intent_json TEXT NOT NULL`
  - `changes_json TEXT NOT NULL`
  - `impact_json TEXT NOT NULL`
  - `validation_json TEXT NOT NULL`
  - `status TEXT NOT NULL` (`planned` | `applied` | `rolled_back`)
  - `apply_json TEXT NOT NULL` (empty `{}` for `planned`)
- `session_last_selfmod_plan`
  - `session_id TEXT PRIMARY KEY`
  - `plan_id TEXT NOT NULL`
  - `updated_at TEXT NOT NULL`

Notes:

- Store JSON as text for ease of replay/debug and future offline analyzers (ADR 0006 bleed-through).
- Use deterministic ordering inside stored arrays/objects where feasible.

#### 2.3 Tools

Add two built-in tools and register them in `src/agent/tools/registry/construction.rs`:

1) `selfmod_plan` (no repo writes)
   - Input:
     - `intent: { what: string, why: string, risks: string }`
     - `changes: [{ path: string, new_content: string }]`
     - optional: `impact: { max_depth?: int, max_nodes?: int }`
     - optional: `scp_hash?: string` (if the turn injected SCP; otherwise allow empty)
   - Behavior:
     - Validate each `path` using existing `validate_path()` rules.
     - Compute and store `old_hash` for each targeted file (hash current content, empty if missing).
     - Run GraphStore impact expansion seeded by changed file paths.
     - Derive a deterministic validation plan:
       - If reachable test symbols exist (from graph), produce targeted `cargo test <name>` commands (cap list).
       - Always include `cargo test` as fallback.
     - Persist the plan and set `session_last_selfmod_plan`.
     - Output a concise summary plus `plan_id`.

2) `selfmod_apply` (repo writes + validation + rollback)
   - Input:
     - `plan_id: string`
     - optional: `strategy: "inplace" | "git_worktree"` (default from config)
     - optional: `validation_mode: "auto" | "full" | "custom"` (default `auto`)
     - optional: `custom_commands: string[]` (required if `custom`)
   - Behavior:
     - Load the plan; verify file hashes match stored `old_hash` values (otherwise refuse with “stale plan”).
     - If `strategy="git_worktree"`: return a clear “not implemented” error message (stub), but keep schema stable.
     - Implement `strategy="inplace"`:
       - Read and store old file contents in memory for rollback.
       - Write all new contents.
       - Run validations:
         - `auto`: targeted commands (if any) first; if none, run `cargo test`; if targeted fails, run `cargo test`.
         - `full`: run `cargo test` only.
         - `custom`: run exactly `custom_commands` in order.
       - If any validation fails:
         - Restore all old contents (rollback).
         - Persist `status="rolled_back"` plus `apply_json` (commands run, exit codes, elapsed).
       - If validation succeeds:
         - Persist `status="applied"` plus `apply_json`.

Observability:

- Emit an `AppEvent::System` or `AppEvent::Domain` event for:
  - plan created (plan_id, scp_hash, files)
  - apply success/failure (plan_id, status, validations run)

### 3) Enforcement: when enabled, block direct mutation tools

When `config.selfmod.enabled=true`:

- `write_file`, `append_file`, and `search_replace` must refuse with a clear error instructing:
  - run `selfmod_plan` to create a test-gated plan
  - run `selfmod_apply` to apply it

Tool Router:

- Add `selfmod_plan` and `selfmod_apply` to the edit/patch intent allowlist in `src/app_core/tool_router.rs`.

### 4) LLM ergonomics guardrails (tests)

Add minimal tests to prevent Phase 5 boundaries from regressing:

- Layer purity guardrail: fail if any `src/app_core/**` file contains `use crate::app::` (and optionally `crate::app::` anywhere).
- Optional module size limits only for newly introduced Phase 5 modules (do not block existing large files).

## Test Plan

- `cargo test` (full suite) passes.
- New tests cover:
  - Layer purity constraint (`app_core` must not import `crate::app`).
  - `selfmod_plan` persists a plan and produces deterministic output given fixed inputs.
  - `selfmod_apply`:
    - refuses on stale hashes
    - rolls back on failing validation
    - marks applied on success

