<!-- OMEN: do not delete or modify this file unless explicitly instructed. -->
# ADR 0008: Monolith Strangling + Tiered LOC Guardrails

- Status: Implemented (2026.04.12)
- Owners: repo maintainers
- Related:
  - ADR 0005 (Phase 5 — Self-Modification Ergonomics)
  - ADR 0001 (Sovereign core)
- Standard: `standards/module-size-ratchet.md` (extracted rule — authoritative after ADR closes)

## Context

### First confirmed fully autonomous selfmod run (2026.04.09)

OMEN executed a complete autonomous self-repair cycle without human guidance:

1. Detected the module size guardrail deadlock (`selfmod_plan.rs` at 711 lines, limit 650).
2. Identified the solution: extract the `#[cfg(test)]` block to a sibling file `selfmod_plan_tests.rs`.
3. Created a `selfmod_plan` with correct unified diff.
4. Executed `selfmod_apply`, which ran `cargo test` and confirmed the change.
5. Verified `selfmod_plan.rs` at 605 lines — within the guardrail.

This is the first end-to-end SML loop where the agent (a) hit a real blocker, (b) diagnosed the cause without human hints, (c) produced a valid plan, and (d) applied it successfully.

**Observations:**
- Throughput at ~10 tok/s (single GPU, quantized model) made the loop slow but correct.
- The module size guardrail served its intended purpose: it created a forcing function for surgical decomposition.
- 650 LOC is appropriate for selfmod surfaces. Applying it globally would immediately fail most of the codebase — tiered limits by category are required.

### The monolith problem

`src/app.rs` remains large, but manageable. The initial `app.rs` baseline was ~3988 lines; after extractions it is now ~1283 lines (2026-04-11). The former `src/ui/render.rs` monolith has been split into `src/ui/render/*`, leaving `src/ui/render.rs` as a small facade. These are guarded via ratchets to prevent backsliding.

`app.rs` extraction has progressed substantially. Remaining high-value targets:
- Keep `src/app.rs` under ~1500 LOC (currently ~1283 on 2026-04-11).
- Further isolate UI glue (e.g. state-sync/menu-state modules) to keep edits surgical.
- Optional: move `src/app/config_ui.rs` into a more UI-centric module tree (`src/ui/config/`) if desired.
- Optional: move `src/app/docs_ingest_ui.rs` into a more UI-centric module tree (`src/ui/docs_ingest/`) if desired.
- Continue tightening the state sync bridge — already partially bridged via `sync_from_archon_state`.

This is **unfinished strangling**, not an architecture flaw.

## Decision

### Tiered LOC limits

Different surfaces have different volatility and risk profiles:

| Category | Limit | Rationale |
|---|---|---|
| `src/agent/tools/selfmod/` | 650 | Surgical selfmod surfaces — OMEN edits these autonomously |
| `src/app_core/selfmod_inventory.rs` | 850 | Already-established limit |
| `src/app_core/bus_commands.rs` | 1000 | Now within `app_core` category limit (no individual ratchet) |
| `src/app_core/**/*.rs` | 1000 | Core state/logic — medium volatility |
| `src/agent/tools/**/*.rs` (non-selfmod) | 1200 | Tool implementations — larger but still bounded |
| `src/editor_core.rs` (ratchet) | 132 | Facade for editor core types; must stay thin (was 130 lines on 2026-04-11) |
| `src/editor_core/buffer.rs` (ratchet) | 979 | Editor buffer implementation (was 977 lines on 2026-04-11) |
| `src/agent/session.rs` (ratchet) | 592 | LLM session coordinator; tightened to `actual + 2` |
| `src/app/key_router.rs` (ratchet) | 720 | Keyboard dispatcher; just above current 716 |
| `src/config.rs` (ratchet) | 710 | Config schema; just above current 701 |
| `src/app.rs` (ratchet) | 1285 | Tightened after extractions; just above current 1283 |
| `src/app/draw.rs` (ratchet) | 934 | Extracted draw/render glue; just above current 932 |
| `src/app/input_handlers.rs` (ratchet) | 368 | Extracted key handling glue; just above current 366 |
| `src/app/memory_context.rs` (ratchet) | 170 | Extracted memory-context builder; just above current 168 |
| `src/app/config_ui.rs` (ratchet) | 1004 | Extracted config editor surface; just above current 1002 |
| `src/app/docs_ingest_ui.rs` (ratchet) | 347 | Extracted docs ingest UI surface; just above current 345 |
| `src/ui/render.rs` (ratchet) | 27 | Facade must stay thin (was 25 lines on 2026-04-11) |
| `src/ui/render/overlays.rs` (ratchet) | 15 | Facade must stay thin (was 13 lines on 2026-04-11) |
| `src/ui/render/overlays/docs.rs` (ratchet) | 259 | Docs overlays (was 257 lines on 2026-04-11) |
| `src/ui/render/overlays/health.rs` (ratchet) | 194 | Health/debug overlays (tightened 2026-04-12) |
| `src/ui/render/overlays/pickers.rs` (ratchet) | 208 | Sessions/MCP/pickers overlays (was 206 lines on 2026-04-11) |
| `src/ui/render/overlays/plan.rs` (ratchet) | 51 | Plan overlay (was 49 lines on 2026-04-11) |
| `src/ui/render/overlays/prompts.rs` (ratchet) | 183 | Prompts overlays (was 181 lines on 2026-04-11) |
| `src/ui/render/overlays/security.rs` (ratchet) | 119 | Security settings overlay (was 117 lines on 2026-04-11) |
| `src/ui/render/config.rs` (ratchet) | 467 | Extracted config draw helpers (was 465 lines on 2026-04-11) |
| `src/ui/render/panes.rs` (ratchet) | 374 | Extracted core panes (was 372 lines on 2026-04-11) |
| `src/ui/render/layout.rs` (ratchet) | 128 | Extracted layout renderer (was 126 lines on 2026-04-11) |
| `src/ui/render/status.rs` (ratchet) | 161 | Extracted status bar renderer (was 159 lines on 2026-04-11) |
| `src/ui/render/help.rs` (ratchet) | 75 | Extracted help popup (was 73 lines on 2026-04-11) |
| `src/ui/render/text.rs` (ratchet) | 78 | Extracted text wrapping helpers (was 76 lines on 2026-04-11) |
| `src/app_core/context_pipeline.rs` (ratchet) | 777 | No-backsliding ratchet (was 775 lines on 2026-04-11) |
| `src/app_core/state/archon.rs` (ratchet) | 773 | No-backsliding ratchet (was 771 lines on 2026-04-11) |
| `src/llm/openai_compat.rs` (ratchet) | 617 | No-backsliding ratchet (tightened 2026-04-12) |
| `src/mcp/client.rs` (ratchet) | 536 | No-backsliding ratchet (was 534 lines on 2026-04-11) |
| `src/app_core/agent_orchestrator.rs` (ratchet) | 504 | No-backsliding ratchet (was 502 lines on 2026-04-11) |

**Ratchet strategy**: set the limit just above current size so any new growth fails immediately. After each extraction, lower the limit to the new size. The guardrail tightens over time without requiring a big-bang refactor.

### Extraction roadmap

Next slices (keep momentum, avoid new monoliths):

1. **app.rs is at goal** (~1281 lines as of 2026-04-11, target was ≤1500). Keep the ratchet tight; lower it after any further extractions.
2. **Keep UI rendering surgical**: continue splitting any UI modules that approach 1000 LOC (notably `src/app/config_ui.rs` and any future `src/ui/render/*` growth).
3. **Keep large core modules stable**: new ratchets prevent stealth growth in `context_pipeline`, `archon`, `lmstudio`, `mcp/client`, and `agent_orchestrator`.
4. **Continue tightening state sync bridge**: already partially bridged via `sync_from_archon_state`; gradually migrate stable UI-derived state into sovereign/core pathways where appropriate.

After each extraction, lower the ratchet limit to match the new line count.

## Implemented (rolling)

### 2026.04.09 — Initial tiered limits + ratchets

- Added tiered LOC guardrail checks to `src/app_core/guardrails_tests/module_sizes.rs`:
  - `src/app_core/**/*.rs`: 1000
  - `src/app_core/bus_commands.rs` ratchet: 1095
  - `src/agent/tools/**/*.rs` (non-selfmod): 1200
  - `src/app.rs` ratchet (tightens over time; see table above)
  - `src/app/config_ui.rs` ratchet (see table above)
  - `src/app/docs_ingest_ui.rs` ratchet (see table above)
  - `src/ui/render.rs` ratchet: 2390 (pre-split; later replaced by per-module ratchets)

### 2026.04.09 — Second slice: ratchets for unguarded stable infrastructure

- Added ratchets for four previously unguarded files:
  - `src/editor_core.rs`: 1190 (pre-split; later replaced by facade + `src/editor_core/buffer.rs` ratchets)
  - `src/agent/session.rs`: 900 (LLM session coordinator, was 891 lines)
  - `src/app/key_router.rs`: 720 (keyboard event dispatcher, was 716 lines)
  - `src/config.rs`: 710 (configuration schema, was 701 lines)
- `src/agent/tools/docs/document_codebase.rs` (1102 lines) confirmed covered by existing 1200-line agent/tools check — no separate ratchet needed.
- All guardrail tests now pass. Coverage is complete for known large files.

### 2026.04.11 — app.rs extractions (menu state + draw/input glue)

- `update_menu_state`, `refresh_themes`, and `apply_menu_state` extracted from `app.rs` into `src/app/menu_state.rs` (58 lines).
- `apply_menu_state` is a free function (no `App` dependency), making it testable without a full `App` instance.
- `draw`/markdown rendering helpers extracted from `app.rs` into `src/app/draw.rs`.
- Key handling + pane-input glue extracted from `app.rs` into `src/app/input_handlers.rs` (including input send logic).
- Memory-context builder extracted from `app.rs` into `src/app/memory_context.rs`.
- `src/app.rs` reduced to ~1283 lines; ratchets tightened for `app.rs`, `app/draw.rs`, `app/input_handlers.rs`, and `app/memory_context.rs`.
- Added `src/app_tests/menu_toggle_invariant.rs` — `#[ignore]` invariant test that will pass when the SML benchmark wire-up is complete.
  - Note: this check is intentionally **non-blocking** (product-surface string invariant). The maintained path is the eval harness: `omen eval run EXP_001_menu_toggle` (writes artifacts under `./.omen/evals/` and surfaces status in the Health overlay).

### 2026.04.11 — Split `src/ui/render.rs` into submodules

- `src/ui/render.rs` converted into a thin facade that re-exports render surfaces.
- Old monolith split into `src/ui/render/{overlays,panes,config,layout,status,help,text}.rs`.
- Guardrails updated to ratchet each new render submodule independently.

### 2026.04.11 — Split `src/ui/render/overlays.rs` by theme

- `src/ui/render/overlays.rs` converted into a thin facade that re-exports overlay surfaces.
- Overlays split into `src/ui/render/overlays/{docs,health,pickers,plan,prompts,security}.rs`.
- Guardrails updated to ratchet the facade and each overlay submodule.

### 2026.04.11 — Add ratchets for large unguarded files

- Added no-backsliding ratchets for:
  - `src/app_core/context_pipeline.rs`
  - `src/app_core/state/archon.rs`
  - `src/llm/openai_compat.rs`
  - `src/mcp/client.rs`
  - `src/app_core/agent_orchestrator.rs`

### 2026.04.11 — Split `src/editor_core.rs` into facade + buffer

- `src/editor_core.rs` converted into a thin facade for types and re-exports.
- Editor implementation moved into `src/editor_core/buffer.rs`.
- Guardrails updated to ratchet both files.

### 2026.04.12 — Tighten stale/loose ratchets

- Tightened per-file ratchets to `actual_lines + 2` in `src/app_core/guardrails_tests/module_sizes.rs`.
- Updated the ratchet table in `standards/module-size-ratchet.md` to match.
- Extracted `ToolBatch` machinery from `src/app_core/bus_commands.rs` into `src/app_core/bus_commands/tool_batch.rs`, bringing `bus_commands.rs` under the 1000-LOC `app_core` category limit and removing its individual ratchet.

## Success criteria

- Every extraction from `app.rs` is followed by lowering the ratchet limit.
- `cargo test module_sizes` is the canonical check — CI enforces it.
- When `app.rs` reaches ~1500 lines, it earns a standard non-ratchet limit.

---

## Closing Criteria

This ADR is closed; the ongoing ratchet discipline lives in `standards/module-size-ratchet.md`.
