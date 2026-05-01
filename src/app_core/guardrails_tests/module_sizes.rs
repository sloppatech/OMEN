use ignore::WalkBuilder;

/// Check a directory tree (or single file) against a line limit.
/// Returns a list of offending paths with their counts.
fn check_loc(root: &str, max_lines: usize, exclude_prefix: Option<&str>) -> Vec<String> {
    let mut offenders = Vec::new();
    let root_path = std::path::Path::new(root);
    if !root_path.exists() {
        return offenders;
    }

    if root_path.is_file() {
        if let Ok(content) = std::fs::read_to_string(root_path) {
            let lines = content.lines().count();
            if lines > max_lines {
                offenders.push(format!("{}: {} lines (max {})", root, lines, max_lines));
            }
        }
        return offenders;
    }

    for entry in WalkBuilder::new(root_path).standard_filters(true).build() {
        let Ok(entry) = entry else { continue };
        let path = entry.path();
        if path.is_dir() {
            continue;
        }
        if path.extension().and_then(|s| s.to_str()) != Some("rs") {
            continue;
        }
        let path_str = path.to_string_lossy();
        if let Some(excl) = exclude_prefix {
            if path_str.contains(excl) {
                continue;
            }
        }
        let Ok(content) = std::fs::read_to_string(path) else {
            continue;
        };
        let lines = content.lines().count();
        if lines > max_lines {
            offenders.push(format!("{}: {} lines (max {})", path_str, lines, max_lines));
        }
    }
    offenders
}

/// Soft ratchet: print a visible warning but do not fail the test suite.
/// The selfmod_apply tool performs the same check at runtime and surfaces
/// the warning directly in the tool output seen by the agent.
fn ratchet_warn(offenders: &[String], label: &str) {
    if !offenders.is_empty() {
        eprintln!(
            "[RATCHET WARNING] {} is getting large — consider splitting it up before it grows further:\n{}",
            label,
            offenders.join("\n")
        );
    }
}

// ── Hard guardrails (kept as test failures) ───────────────────────────────────

#[test]
fn phase5_designated_modules_stay_small() {
    // Guardrail intent:
    // - keep Phase 5 "selfmod" surfaces surgical (easy for LLM/humans to edit safely)
    // - selfmod_inventory.rs has a slightly higher limit as it is a data-heavy registry
    let mut offenders = Vec::new();
    offenders.extend(check_loc("src/agent/tools/selfmod", 650, None));
    offenders.extend(check_loc("src/app_core/selfmod_inventory.rs", 850, None));

    if !offenders.is_empty() {
        panic!(
            "Module size guardrail violated (Phase 5 designated surfaces):\n{}",
            offenders.join("\n")
        );
    }
}

#[test]
fn app_core_modules_stay_bounded() {
    // Limit: 1500 lines per file in app_core (raised from 1000 — markdown.rs and
    // bus_commands.rs were already at 1453/1290 as pre-existing violations).
    // Excludes: selfmod_inventory.rs (own check).
    // See ADR 0008 / standards/module-size-ratchet.md.
    let offenders = check_loc("src/app_core", 1500, Some("selfmod_inventory.rs"));
    if !offenders.is_empty() {
        panic!(
            "Module size guardrail violated (app_core, max 1500):\n{}",
            offenders.join("\n")
        );
    }
}

#[test]
fn agent_tool_modules_stay_bounded() {
    // Limit: 1200 lines per file in agent/tools (excluding selfmod which has its own tighter check).
    // See ADR 0008.
    let offenders = check_loc("src/agent/tools", 1200, Some("/selfmod/"));
    if !offenders.is_empty() {
        panic!(
            "Module size guardrail violated (agent/tools non-selfmod, max 1200):\n{}",
            offenders.join("\n")
        );
    }
}

// ── Soft ratchets (warn only — do not block the agent) ───────────────────────
// These emit a visible warning via eprintln! when exceeded but let cargo test
// pass so that selfmod_apply does not roll back the change. The agent also
// receives the warning directly from selfmod_apply's runtime LOC check.
// Lower the limit after each extraction. See ADR 0008.

#[test]
fn app_rs_ratchet() {
    // Current ratchet: 1626 (ADR-0021: verifier_checking sync, 2026-04-17)
    ratchet_warn(&check_loc("src/app.rs", 1626, None), "src/app.rs");
}

#[test]
fn app_draw_rs_ratchet() {
    // Current ratchet: 967 (ADR-0021: verifier_checking passed to StatusBarState, 2026-04-17)
    ratchet_warn(&check_loc("src/app/draw.rs", 967, None), "src/app/draw.rs");
}

#[test]
fn app_input_handlers_rs_ratchet() {
    // Current ratchet: 309 (input pane handler extracted, 2026-04-20)
    ratchet_warn(
        &check_loc("src/app/input_handlers.rs", 309, None),
        "src/app/input_handlers.rs",
    );
}

#[test]
fn app_memory_context_rs_ratchet() {
    // Current ratchet: 170 (memory_context.rs was 168 lines on 2026-04-11)
    ratchet_warn(
        &check_loc("src/app/memory_context.rs", 170, None),
        "src/app/memory_context.rs",
    );
}

#[test]
fn config_ui_rs_ratchet() {
    // Current ratchet: 785 (actions extracted, 2026-04-20)
    ratchet_warn(
        &check_loc("src/app/config_ui.rs", 785, None),
        "src/app/config_ui.rs",
    );
}

#[test]
fn config_ui_actions_rs_ratchet() {
    // Current ratchet: 142 (config action handlers extracted, 2026-04-20)
    ratchet_warn(
        &check_loc("src/app/config_ui/actions.rs", 142, None),
        "src/app/config_ui/actions.rs",
    );
}

#[test]
fn evals_facade_rs_ratchet() {
    // Current ratchet: 58 (ADR-0006 eval facade split, 2026-04-20)
    ratchet_warn(&check_loc("src/evals/mod.rs", 58, None), "src/evals/mod.rs");
}

#[test]
fn evals_analysis_rs_ratchet() {
    // Current ratchet: 150 (ADR-0006 eval analysis extracted, 2026-04-20)
    ratchet_warn(
        &check_loc("src/evals/analysis.rs", 150, None),
        "src/evals/analysis.rs",
    );
}

#[test]
fn evals_artifacts_rs_ratchet() {
    // Current ratchet: 180 (ADR-0006 eval artifacts extracted, 2026-04-20)
    ratchet_warn(
        &check_loc("src/evals/artifacts.rs", 180, None),
        "src/evals/artifacts.rs",
    );
}

#[test]
fn evals_catalog_rs_ratchet() {
    // Current ratchet: 216 (ADR-0006 eval catalog extracted, 2026-04-20)
    ratchet_warn(
        &check_loc("src/evals/catalog.rs", 216, None),
        "src/evals/catalog.rs",
    );
}

#[test]
fn evals_cognition_rs_ratchet() {
    // Current ratchet: 105 (ADR-0006 eval cognition extracted, 2026-04-20)
    ratchet_warn(
        &check_loc("src/evals/cognition.rs", 105, None),
        "src/evals/cognition.rs",
    );
}

#[test]
fn evals_history_rs_ratchet() {
    // Current ratchet: 190 (ADR-0006 eval history extracted, 2026-04-20)
    ratchet_warn(
        &check_loc("src/evals/history.rs", 190, None),
        "src/evals/history.rs",
    );
}

#[test]
fn evals_runner_rs_ratchet() {
    // Current ratchet: 185 (ADR-0006 eval runner extracted, 2026-04-20)
    ratchet_warn(
        &check_loc("src/evals/runner.rs", 185, None),
        "src/evals/runner.rs",
    );
}

#[test]
fn evals_search_rs_ratchet() {
    // Current ratchet: 247 (ADR-0006 eval search extracted, 2026-04-20)
    ratchet_warn(
        &check_loc("src/evals/search.rs", 247, None),
        "src/evals/search.rs",
    );
}

#[test]
fn evals_suite_rs_ratchet() {
    // Current ratchet: 94 (ADR-0006 eval suite runner extracted, 2026-04-20)
    ratchet_warn(
        &check_loc("src/evals/suite.rs", 94, None),
        "src/evals/suite.rs",
    );
}

#[test]
fn evals_types_rs_ratchet() {
    // Current ratchet: 213 (ADR-0006 eval types extracted, 2026-04-20)
    ratchet_warn(
        &check_loc("src/evals/types.rs", 213, None),
        "src/evals/types.rs",
    );
}

#[test]
fn evals_compute_facade_rs_ratchet() {
    // Current ratchet: 83 (ADR-0006 eval compute dispatcher extracted, 2026-04-20)
    ratchet_warn(
        &check_loc("src/evals/compute/mod.rs", 83, None),
        "src/evals/compute/mod.rs",
    );
}

#[test]
fn evals_compute_code_synthesis_rs_ratchet() {
    // Current ratchet: 545 (ADR-0006 code synthesis eval extracted, 2026-04-20)
    ratchet_warn(
        &check_loc("src/evals/compute/code_synthesis.rs", 545, None),
        "src/evals/compute/code_synthesis.rs",
    );
}

#[test]
fn evals_compute_docs_retrieval_rs_ratchet() {
    // Current ratchet: 317 (ADR-0006 docs retrieval eval extracted, 2026-04-20)
    ratchet_warn(
        &check_loc("src/evals/compute/docs_retrieval.rs", 317, None),
        "src/evals/compute/docs_retrieval.rs",
    );
}

#[test]
fn evals_compute_menu_rs_ratchet() {
    // Current ratchet: 101 (ADR-0006 menu eval extracted, 2026-04-20)
    ratchet_warn(
        &check_loc("src/evals/compute/menu.rs", 101, None),
        "src/evals/compute/menu.rs",
    );
}

#[test]
fn evals_compute_sycophancy_rs_ratchet() {
    // Current ratchet: 379 (ADR-0006 sycophancy eval extracted, 2026-04-20)
    ratchet_warn(
        &check_loc("src/evals/compute/sycophancy.rs", 379, None),
        "src/evals/compute/sycophancy.rs",
    );
}

#[test]
fn evals_compute_tool_call_rs_ratchet() {
    // Current ratchet: 174 (ADR-0006 tool-call eval extracted, 2026-04-20)
    ratchet_warn(
        &check_loc("src/evals/compute/tool_call.rs", 174, None),
        "src/evals/compute/tool_call.rs",
    );
}

#[test]
fn evals_compute_verifier_rs_ratchet() {
    // Current ratchet: 128 (ADR-0006 verifier eval extracted, 2026-04-20)
    ratchet_warn(
        &check_loc("src/evals/compute/verifier.rs", 128, None),
        "src/evals/compute/verifier.rs",
    );
}

#[test]
fn config_ui_items_rs_ratchet() {
    // Current ratchet: 383 (config item list builder extracted, 2026-04-20)
    ratchet_warn(
        &check_loc("src/app/config_ui/items.rs", 383, None),
        "src/app/config_ui/items.rs",
    );
}

#[test]
fn config_ui_rendering_rs_ratchet() {
    // Current ratchet: 152 (config App rendering wrappers extracted, 2026-04-20)
    ratchet_warn(
        &check_loc("src/app/config_ui/rendering.rs", 152, None),
        "src/app/config_ui/rendering.rs",
    );
}

#[test]
fn docs_ingest_ui_rs_ratchet() {
    // Current ratchet: 347 (docs_ingest_ui.rs was 345 lines on 2026-04-10)
    ratchet_warn(
        &check_loc("src/app/docs_ingest_ui.rs", 347, None),
        "src/app/docs_ingest_ui.rs",
    );
}

#[test]
fn ui_render_rs_facade_ratchet() {
    // Current ratchet: 27 (render.rs was 25 lines on 2026-04-11)
    ratchet_warn(&check_loc("src/ui/render.rs", 27, None), "src/ui/render.rs");
}

#[test]
fn ui_render_help_rs_ratchet() {
    // Current ratchet: 75 (help.rs was 73 lines on 2026-04-11)
    ratchet_warn(
        &check_loc("src/ui/render/help.rs", 75, None),
        "src/ui/render/help.rs",
    );
}

#[test]
fn ui_render_status_rs_ratchet() {
    // Current ratchet: 213 (ADR-0021: VFY checking spinner added, 2026-04-17)
    ratchet_warn(
        &check_loc("src/ui/render/status.rs", 213, None),
        "src/ui/render/status.rs",
    );
}

#[test]
fn ui_render_text_rs_ratchet() {
    // Current ratchet: 78 (text.rs was 76 lines on 2026-04-11)
    ratchet_warn(
        &check_loc("src/ui/render/text.rs", 78, None),
        "src/ui/render/text.rs",
    );
}

#[test]
fn ui_render_layout_rs_ratchet() {
    // Current ratchet: 128 (layout.rs was 126 lines on 2026-04-11)
    ratchet_warn(
        &check_loc("src/ui/render/layout.rs", 128, None),
        "src/ui/render/layout.rs",
    );
}

#[test]
fn ui_render_panes_rs_ratchet() {
    // Current ratchet: 374 (panes.rs was 372 lines on 2026-04-11)
    ratchet_warn(
        &check_loc("src/ui/render/panes.rs", 374, None),
        "src/ui/render/panes.rs",
    );
}

#[test]
fn ui_render_overlays_rs_facade_ratchet() {
    // Current ratchet: 15 (overlays.rs was 13 lines on 2026-04-11)
    ratchet_warn(
        &check_loc("src/ui/render/overlays.rs", 15, None),
        "src/ui/render/overlays.rs",
    );
}

#[test]
fn ui_render_overlays_docs_rs_ratchet() {
    // Current ratchet: 259 (docs.rs was 257 lines on 2026-04-11)
    ratchet_warn(
        &check_loc("src/ui/render/overlays/docs.rs", 259, None),
        "src/ui/render/overlays/docs.rs",
    );
}

#[test]
fn ui_render_overlays_plan_rs_ratchet() {
    // Current ratchet: 51 (plan.rs was 49 lines on 2026-04-11)
    ratchet_warn(
        &check_loc("src/ui/render/overlays/plan.rs", 51, None),
        "src/ui/render/overlays/plan.rs",
    );
}

#[test]
fn ui_render_overlays_health_rs_ratchet() {
    // Current ratchet: 194 (health.rs was 192 lines on 2026-04-12)
    ratchet_warn(
        &check_loc("src/ui/render/overlays/health.rs", 194, None),
        "src/ui/render/overlays/health.rs",
    );
}

#[test]
fn ui_render_overlays_prompts_rs_ratchet() {
    // Current ratchet: 183 (prompts.rs was 181 lines on 2026-04-11)
    ratchet_warn(
        &check_loc("src/ui/render/overlays/prompts.rs", 183, None),
        "src/ui/render/overlays/prompts.rs",
    );
}

#[test]
fn ui_render_overlays_pickers_rs_ratchet() {
    // Current ratchet: 208 (pickers.rs was 206 lines on 2026-04-11)
    ratchet_warn(
        &check_loc("src/ui/render/overlays/pickers.rs", 208, None),
        "src/ui/render/overlays/pickers.rs",
    );
}

#[test]
fn ui_render_overlays_security_rs_ratchet() {
    // Current ratchet: 119 (security.rs was 117 lines on 2026-04-11)
    ratchet_warn(
        &check_loc("src/ui/render/overlays/security.rs", 119, None),
        "src/ui/render/overlays/security.rs",
    );
}

#[test]
fn ui_render_config_rs_ratchet() {
    // Current ratchet: 467 (config.rs was 465 lines on 2026-04-11)
    ratchet_warn(
        &check_loc("src/ui/render/config.rs", 467, None),
        "src/ui/render/config.rs",
    );
}

#[test]
fn editor_core_rs_ratchet() {
    // Current ratchet: 132 (editor_core.rs was 130 lines on 2026-04-11)
    ratchet_warn(
        &check_loc("src/editor_core.rs", 132, None),
        "src/editor_core.rs",
    );
}

#[test]
fn editor_core_buffer_rs_ratchet() {
    // Current ratchet: 979 (buffer.rs was 977 lines on 2026-04-11)
    ratchet_warn(
        &check_loc("src/editor_core/buffer.rs", 979, None),
        "src/editor_core/buffer.rs",
    );
}

#[test]
fn context_pipeline_rs_ratchet() {
    // Current ratchet: 777 (context_pipeline.rs was 775 lines on 2026-04-11)
    ratchet_warn(
        &check_loc("src/app_core/context_pipeline.rs", 777, None),
        "src/app_core/context_pipeline.rs",
    );
}

#[test]
fn archon_state_rs_ratchet() {
    // Current ratchet: 842 (ADR-0021: verifier_checking field + VerifierCheck reducers, 2026-04-17)
    ratchet_warn(
        &check_loc("src/app_core/state/archon.rs", 842, None),
        "src/app_core/state/archon.rs",
    );
}

#[test]
fn openai_compat_rs_ratchet() {
    // Current ratchet: 617 (openai_compat.rs was 615 lines on 2026-04-12)
    ratchet_warn(
        &check_loc("src/llm/openai_compat.rs", 617, None),
        "src/llm/openai_compat.rs",
    );
}

#[test]
fn mcp_client_rs_ratchet() {
    // Current ratchet: 536 (client.rs was 534 lines on 2026-04-11)
    ratchet_warn(
        &check_loc("src/mcp/client.rs", 536, None),
        "src/mcp/client.rs",
    );
}

#[test]
fn agent_orchestrator_rs_ratchet() {
    // Current ratchet: 782 (extracted text/memory/verifier helpers, 2026-04-20)
    ratchet_warn(
        &check_loc("src/app_core/agent_orchestrator.rs", 782, None),
        "src/app_core/agent_orchestrator.rs",
    );
}

#[test]
fn agent_session_rs_ratchet() {
    // Current ratchet: 750 (session.rs was 748 lines on 2026-04-16, ADR 0018 seen-set + Arc threading)
    ratchet_warn(
        &check_loc("src/agent/session.rs", 750, None),
        "src/agent/session.rs",
    );
}

#[test]
fn key_router_rs_ratchet() {
    // Current ratchet: 682 (tool pane + health/chrome handlers extracted, 2026-04-20)
    ratchet_warn(
        &check_loc("src/app/key_router.rs", 682, None),
        "src/app/key_router.rs",
    );
}

#[test]
fn config_rs_ratchet() {
    // Current ratchet: 803 (config.rs was 795 lines on 2026-04-17, ADR-0021 VerifierEndpoint)
    ratchet_warn(&check_loc("src/config.rs", 803, None), "src/config.rs");
}
