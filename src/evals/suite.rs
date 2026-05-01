use anyhow::Result;

use crate::config::Config;

use super::artifacts::{
    make_run_id, path_relative_to_repo_root, run_dir, suite_run_dir, write_json,
};
use super::catalog::{suite_definition, EvalId, SuiteId};
use super::runner::run_eval;
use super::{EvalSuiteMemberRunSummary, EvalSuiteSummary, RunEvalOptions, RunSuiteOptions};

pub async fn run_eval_suite(
    suite_id: SuiteId,
    config: &Config,
    opts: RunSuiteOptions,
) -> Result<EvalSuiteSummary> {
    let suite = suite_definition(suite_id);
    let run_id = make_run_id();
    let started_at = chrono::Utc::now().to_rfc3339();
    let mut members = Vec::new();
    let mut weighted_sum = 0.0;
    let mut weight_total = 0.0;
    let mut passed = true;

    for member in &suite.members {
        let (result, _analysis, _ok) = run_eval(
            member.eval_id,
            config,
            RunEvalOptions {
                strict: false,
                analyze: opts.analyze,
                notes: opts.notes.clone(),
                variant: None,
                update_latest_pointer: true,
            },
        )
        .await?;

        if member.required && !result.passed {
            passed = false;
        }
        if member.contribute_to_score {
            weighted_sum += result.score * member.weight;
            weight_total += member.weight;
        }
        members.push(EvalSuiteMemberRunSummary {
            eval_id: result.eval_id.clone(),
            run_id: result.run_id.clone(),
            passed: result.passed,
            score: result.score,
            weight: member.weight,
            required: member.required,
            contribute_to_score: member.contribute_to_score,
            result_path: path_relative_to_repo_root(
                &run_dir(&result.eval_id, &result.run_id).join("result.json"),
            ),
        });
    }

    // ADR 0019 Phase 5.1: synthesise epistemic lessons from audit JSONL when the suite
    // contains EVAL_104 and analysis is enabled.
    if opts.analyze
        && suite
            .members
            .iter()
            .any(|m| m.eval_id == EvalId::Eval104SycophancyGuard)
    {
        let _ =
            crate::app_core::epistemic_analyzer::run_and_persist_epistemic_lessons(&run_id).await;
    }

    let summary = EvalSuiteSummary {
        version: "1".to_string(),
        suite_id: suite.id.as_str().to_string(),
        run_id: run_id.clone(),
        started_at_rfc3339: started_at,
        finished_at_rfc3339: chrono::Utc::now().to_rfc3339(),
        passed,
        score: if weight_total == 0.0 {
            0.0
        } else {
            weighted_sum / weight_total
        },
        members,
    };
    let out_dir = suite_run_dir(suite.id.as_str(), &run_id);
    write_json(&out_dir.join("suite.json"), &summary).await?;
    if opts.strict && !summary.passed {
        anyhow::bail!("suite {} failed", suite.id.as_str());
    }
    Ok(summary)
}
