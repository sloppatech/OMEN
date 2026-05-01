<!-- OMEN: do not delete or modify this file unless explicitly instructed. -->
# Standard: Module Size Ratchet Discipline

Extracted from ADR 0008 (Monolith Strangling + Tiered LOC Guardrails).  
Enforced by: `src/app_core/guardrails_tests/module_sizes.rs`  
Check: `cargo test module_sizes`

---

## Tiered Limits

Different surfaces have different volatility and risk profiles. These are the standing
category limits — they apply to every file in scope and do not require explicit ratchets:

| Category | Limit | Rationale |
|---|---|---|
| `src/agent/tools/selfmod/` | 650 | Selfmod surfaces — LLM edits these autonomously; must be surgical |
| `src/app_core/selfmod_inventory.rs` | 850 | Data-heavy registry; slightly higher than selfmod tools |
| `src/app_core/**/*.rs` | 1000 | Core state/logic — medium volatility |
| `src/agent/tools/**/*.rs` (non-selfmod) | 1200 | Tool implementations — bounded but larger |

Files that exceed these limits by historical circumstance carry **individual ratchets** (see
below) until they are extracted down to their category limit.

---

## Ratchet Rule

A ratchet is a per-file ceiling set just above the file's current line count. It prevents
stealth growth without requiring a big-bang refactor.

**Protocol:**
1. When a file is too large for its category limit but cannot be extracted immediately,
   add a ratchet in `module_sizes.rs` set to `current_lines + 2`.
2. After any extraction that reduces the file, **lower the ratchet immediately** to
   `new_lines + 2`. Never leave the old ratchet in place.
3. When the file reaches its category limit, remove the individual ratchet — the category
   check covers it.
4. Never raise a ratchet without a written justification in the test comment explaining
   why the growth is necessary (e.g. "ADR 0011 added `api_key` field — legitimate schema
   growth").

**When to add a new ratchet:**
- Any file over its category limit that is modified (even for an unrelated reason) must
  have a ratchet added before the change is committed.
- Files that are unguarded and exceed 500 LOC should have ratchets added proactively,
  even if they are not currently being modified.

---

## Current Individual Ratchets

These files have individual ratchets because they exceed (or historically exceeded) their
category limit. They are targets for ongoing extraction:

| File | Ratchet | Category limit | Priority |
|------|---------|---------------|----------|
| `src/app.rs` | 1285 | — (no category limit for app root) | Low — already at goal |
| `src/app/config_ui.rs` | 1004 | — | Medium — optional move to `src/ui/config/` |
| `src/app/draw.rs` | 934 | — | Low |
| `src/app/key_router.rs` | 720 | — | Low |
| `src/app/input_handlers.rs` | 368 | — | Low |
| `src/app/memory_context.rs` | 170 | — | Low |
| `src/app/docs_ingest_ui.rs` | 347 | — | Low — optional move to `src/ui/docs_ingest/` |
| `src/app_core/context_pipeline.rs` | 777 | 1000 | Compliant — ratchet is no-backslide only |
| `src/app_core/state/archon.rs` | 773 | 1000 | Compliant — ratchet is no-backslide only |
| `src/agent/session.rs` | 592 | — | Compliant — stale ratchet tightened (2026-04-12) |
| `src/config.rs` | 710 | — | Low |
| `src/editor_core.rs` | 132 | — | Compliant facade |
| `src/editor_core/buffer.rs` | 979 | — | Low |
| `src/llm/openai_compat.rs` | 617 | — | Low |
| `src/mcp/client.rs` | 536 | — | Low |
| `src/app_core/agent_orchestrator.rs` | 504 | — | Low |
| `src/ui/render.rs` | 27 | — | Compliant facade |
| `src/ui/render/overlays.rs` | 15 | — | Compliant facade |
| `src/ui/render/config.rs` | 467 | — | Low |
| `src/ui/render/panes.rs` | 374 | — | Low |
| `src/ui/render/layout.rs` | 128 | — | Low |
| `src/ui/render/status.rs` | 161 | — | Low |
| `src/ui/render/help.rs` | 75 | — | Low |
| `src/ui/render/text.rs` | 78 | — | Low |
| `src/ui/render/overlays/docs.rs` | 259 | — | Low |
| `src/ui/render/overlays/health.rs` | 194 | — | Low |
| `src/ui/render/overlays/pickers.rs` | 208 | — | Low |
| `src/ui/render/overlays/plan.rs` | 51 | — | Low |
| `src/ui/render/overlays/prompts.rs` | 183 | — | Low |
| `src/ui/render/overlays/security.rs` | 119 | — | Low |

`src/app_core/bus_commands.rs` is now under the `src/app_core/**/*.rs` 1000-LOC category limit and no longer has an individual ratchet.

**Priority definition:**
- **High**: file exceeds its category limit — extraction required before the next feature work
  touches it
- **Medium**: file is a candidate for relocation to a more appropriate module tree
- **Low**: ratchet is a no-backslide guard; tighten after any future extraction
- **Stale**: ratchet is significantly above actual LOC — tighten immediately

---

## How to Add a New Ratchet

In `src/app_core/guardrails_tests/module_sizes.rs`, add a test of the form:

```rust
#[test]
fn my_module_rs_ratchet() {
    // Ratchet: my/module.rs must not grow beyond its current size.
    // Lower this limit after each extraction. See standards/module-size-ratchet.md.
    // Current ratchet: NNN (my/module.rs was NNN-2 lines on YYYY-MM-DD)
    let offenders = check_loc("src/my/module.rs", NNN, None);
    if !offenders.is_empty() {
        panic!(
            "my/module.rs ratchet exceeded — extract code before adding more:\n{}",
            offenders.join("\n")
        );
    }
}
```

Update the ratchet table in this file when adding, tightening, or removing a ratchet.

---

## Closing an Individual Ratchet

Remove the ratchet test when **both** conditions are met:
1. The file is at or below its category limit.
2. There is no strong reason to guard a specific lower ceiling (e.g. a facade that must
   stay thin).

When removing, delete the test function and the row from the table above.
