use anyhow::Result;
use std::path::PathBuf;

use crate::config::Config;

use super::analysis::analyze_result;
use super::artifacts::{
    append_audit_line, evals_root_dir, load_latest_pointer, make_run_id,
    path_relative_to_repo_root, run_dir, try_git_revision, write_json,
};
use super::catalog::eval_definition;
use super::cognition::persist_lessons_from_analysis;
use super::compute::compute_eval_async;
use super::history::append_history_point;
use super::{EvalAnalysis, EvalId, EvalResult, LatestEvalPointer, RunEvalOptions};

pub async fn run_eval(
    eval_id: EvalId,
    config: &Config,
    opts: RunEvalOptions,
) -> Result<(EvalResult, Option<EvalAnalysis>, bool)> {
    let run_id = make_run_id();
    let started = chrono::Utc::now().to_rfc3339();
    let eval_id_str = eval_id.as_str().to_string();
    let def = eval_definition(eval_id);

    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let cwd_canonical = cwd
        .canonicalize()
        .unwrap_or(cwd)
        .to_string_lossy()
        .to_string();
    let model_id = config.llm.model.clone();
    let mut snap_config = config.clone();
    snap_config.llm.api_key = None;
    let config_snapshot = match serde_yaml::to_string(&snap_config) {
        Ok(s) if !s.trim().is_empty() => s,
        Ok(_) => "(config snapshot empty)".to_string(),
        Err(e) => format!("(config snapshot serialization failed: {})", e),
    };
    let code_revision = try_git_revision();

    let comp = compute_eval_async(eval_id, config).await?;
    let finished = chrono::Utc::now().to_rfc3339();
    let mut result = EvalResult {
        version: "1".to_string(),
        scoring_version: def.scoring_version.to_string(),
        eval_id: eval_id_str.clone(),
        run_id: run_id.clone(),
        started_at_rfc3339: started,
        finished_at_rfc3339: finished,
        code_revision,
        cwd_canonical,
        model_id,
        config_snapshot,
        notes: opts.notes.clone(),
        execution_mode: def.execution_mode,
        capability: def.capability.to_string(),
        gating: def.gating,
        passed: comp.passed,
        score: comp.score,
        metrics: comp.metrics,
        failures: comp.failures,
        artifacts: serde_json::json!({}),
        variant: opts.variant.clone(),
    };

    let dir = run_dir(&eval_id_str, &run_id);
    let result_path = dir.join("result.json");
    write_json(&result_path, &result).await?;

    let run_log_path = dir.join("run.log");
    let mut run_log = String::new();
    run_log.push_str(&format!("eval_id={}\n", eval_id_str));
    run_log.push_str(&format!("run_id={}\n", run_id));
    run_log.push_str(&format!("passed={}\n", result.passed));
    run_log.push_str(&format!("score={:.6}\n", result.score));
    run_log.push_str(&format!(
        "execution_mode={}\n",
        result.execution_mode.as_str()
    ));
    run_log.push_str(&format!("capability={}\n", result.capability));
    if !result.failures.is_empty() {
        run_log.push_str("\nfailures:\n");
        for f in result.failures.iter().take(64) {
            run_log.push_str(&format!("- {}\n", f));
        }
    }
    tokio::fs::write(&run_log_path, run_log).await?;

    result.artifacts = serde_json::json!({
        "run_log": "run.log",
        "stdout": "stdout.log",
        "stderr": "stderr.log"
    });
    write_json(&result_path, &result).await?;

    let headline = if result.passed { "PASSED" } else { "FAILED" };
    let msg = format!(
        "Eval {} {} score={:.3} run_id={}",
        eval_id_str, headline, result.score, result.run_id
    );
    tokio::fs::write(dir.join("stdout.log"), format!("{}\n", msg)).await?;

    let mut stderr_text = String::new();
    if !result.passed {
        for f in result.failures.iter().take(64) {
            stderr_text.push_str("- ");
            stderr_text.push_str(f);
            stderr_text.push('\n');
        }
    }
    tokio::fs::write(dir.join("stderr.log"), stderr_text).await?;

    append_history_point(&result, &result_path).await?;

    let analysis = if opts.analyze {
        let analysis = analyze_result(&result).await?;
        let analysis_path = dir.join("analysis.json");
        write_json(&analysis_path, &analysis).await?;
        result.artifacts = serde_json::json!({
            "run_log": "run.log",
            "stdout": "stdout.log",
            "stderr": "stderr.log",
            "analysis": "analysis.json"
        });
        write_json(&result_path, &result).await?;
        persist_lessons_from_analysis(&analysis).await?;
        Some(analysis)
    } else {
        None
    };

    if opts.update_latest_pointer {
        let latest = LatestEvalPointer {
            eval_id: eval_id_str.clone(),
            run_id: run_id.clone(),
            result_path: path_relative_to_repo_root(&result_path),
            analysis_path: analysis
                .as_ref()
                .map(|_| path_relative_to_repo_root(&dir.join("analysis.json"))),
            updated_at_rfc3339: chrono::Utc::now().to_rfc3339(),
        };
        write_json(&evals_root_dir().join("latest.json"), &latest).await?;
    }

    println!("{}", msg);
    if !result.passed {
        for f in result.failures.iter().take(8) {
            eprintln!("- {}", f);
        }
        if opts.strict {
            append_audit_line("eval", &msg).await;
            return Ok((result, analysis, false));
        }
    }

    append_audit_line("eval", &msg).await;
    Ok((result, analysis, true))
}

pub async fn analyze_eval_run(eval_id: EvalId, run_id: &str) -> Result<EvalAnalysis> {
    let eval_id_str = eval_id.as_str().to_string();
    let dir = run_dir(&eval_id_str, run_id);
    let result_path = dir.join("result.json");
    let bytes = tokio::fs::read(&result_path).await?;
    let result: EvalResult = serde_json::from_slice(&bytes)?;

    let analysis = analyze_result(&result).await?;
    let analysis_path = dir.join("analysis.json");
    write_json(&analysis_path, &analysis).await?;
    persist_lessons_from_analysis(&analysis).await?;

    if let Some(mut ptr) = load_latest_pointer().await {
        if ptr.eval_id == eval_id_str && ptr.run_id == run_id {
            ptr.analysis_path = Some(path_relative_to_repo_root(&analysis_path));
            ptr.updated_at_rfc3339 = chrono::Utc::now().to_rfc3339();
            write_json(&evals_root_dir().join("latest.json"), &ptr).await?;
        }
    }

    Ok(analysis)
}
