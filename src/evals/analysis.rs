use anyhow::Result;

use super::history::compute_trend_for_eval;
use super::{EvalAnalysis, EvalResult};

pub async fn analyze_result(result: &EvalResult) -> Result<EvalAnalysis> {
    let trend = compute_trend_for_eval(&result.eval_id).await;
    let trend_summary = trend
        .as_ref()
        .map(|t| format!(" trend={} delta={:+.3}", t.status.as_str(), t.delta))
        .unwrap_or_else(|| " trend=insufficient_history".to_string());

    let mut summary = format!(
        "{}: {} score={:.3}{}",
        result.eval_id,
        if result.passed { "PASS" } else { "FAIL" },
        result.score,
        trend_summary
    );
    if !result.failures.is_empty() {
        summary.push_str(&format!("\nFirst failure: {}", result.failures[0]));
    }

    let mut root_causes = Vec::new();
    let mut remember = Vec::new();
    let mut next_steps = Vec::new();

    match result.eval_id.as_str() {
        "EXP_001_menu_toggle" => {
            if result.passed {
                next_steps.push("No action required.".to_string());
            } else {
                next_steps.push(format!(
                    "Reproduce locally with: `omen eval run {} --analyze`.",
                    result.eval_id
                ));
                next_steps.push(
                    "Inspect `result.json` and `run.log` for the exact menu label mismatch."
                        .to_string(),
                );
                if result
                    .failures
                    .iter()
                    .any(|f| f.contains("Security menu missing"))
                {
                    root_causes
                        .push("Security menu definition changed or was removed.".to_string());
                    next_steps.push(
                        "Check `MenuBar::default_menus()` and update the eval if the menu was renamed."
                            .to_string(),
                    );
                }
                if result.failures.iter().any(|f| f.contains("label mismatch")) {
                    root_causes.push(
                        "Security menu status labels drifted from `Config.security` state."
                            .to_string(),
                    );
                    remember.push("Security menu labels must mirror `require_confirmation` and `restrict_to_cwd` with `[X]` / `[ ]` markers.".to_string());
                }
            }
        }
        "EVAL_101_tool_call_quality" => {
            if result.passed {
                next_steps.push("Tool schema and fixture alignment look stable.".to_string());
                remember.push("Tool-routing regression checks should prefer docs_search for offline docs, grep_files for repo text search, and selfmod_plan for repo mutations.".to_string());
            } else {
                root_causes.push(
                    "Tool schema drift or argument-shape drift broke one or more deterministic routing fixtures."
                        .to_string(),
                );
                next_steps.push(
                    "Inspect `ToolRegistry` schemas and `validate_args_basic` expectations for the failing tool IDs."
                        .to_string(),
                );
                next_steps.push(
                    "Keep repo mutation flows on `selfmod_plan`; direct write tools should remain forbidden in this eval."
                        .to_string(),
                );
            }
        }
        "EVAL_102_docs_retrieval_relevance" => {
            if result.passed {
                next_steps.push(
                    "Lexical docs retrieval still ranks the seeded offline corpus correctly."
                        .to_string(),
                );
                remember.push("Offline docs search must preserve crate-filter correctness; lexical DB relevance is gating before semantic retrieval.".to_string());
            } else {
                root_causes.push(
                    "Docs lexical search ranking or crate filtering regressed on the seeded in-process corpus."
                        .to_string(),
                );
                next_steps.push(
                    "Check `docs::search` FTS/LIKE behavior and any ordering changes around crate-filtered queries."
                        .to_string(),
                );
            }
        }
        "EVAL_103_code_synthesis_correctness" => {
            if result.passed {
                next_steps.push(
                    "Guarded selfmod planning/apply/rollback invariants passed on the temp-crate fixtures."
                        .to_string(),
                );
                remember.push("Selfmod must reject no-op and malformed Rust plans, roll back failed validation, and refuse stale plans.".to_string());
            } else {
                root_causes.push(
                    "Selfmod planning or apply/rollback invariants regressed on deterministic temp-crate fixtures."
                        .to_string(),
                );
                next_steps.push(
                    "Inspect selfmod_plan and selfmod_apply validation behavior, especially stale-plan checks and rollback persistence."
                        .to_string(),
                );
            }
        }
        _ => {
            if result.passed {
                next_steps.push("No action required.".to_string());
            } else {
                next_steps.push(format!(
                    "Reproduce locally with: `omen eval run {} --analyze`.",
                    result.eval_id
                ));
            }
        }
    }

    if root_causes.is_empty() && !result.passed {
        root_causes.push(
            "No heuristic match for this failure; inspect `failures` in result.json.".to_string(),
        );
    }
    if next_steps.is_empty() {
        next_steps.push("No action required.".to_string());
    }

    Ok(EvalAnalysis {
        version: "1".to_string(),
        eval_id: result.eval_id.clone(),
        run_id: result.run_id.clone(),
        summary,
        root_causes,
        next_steps,
        remember,
        trend,
    })
}
