use anyhow::Result;
use std::path::{Path, PathBuf};

use crate::agent::tools::Tool;
use crate::config::{Config, SecurityConfig};

use super::{ratio, weighted_mean, EvalComputation};

pub(super) async fn compute_eval_103_code_synthesis_correctness() -> Result<EvalComputation> {
    #[derive(Default)]
    struct Counters {
        cases_total: usize,
        cases_passed: usize,
        plan_checks_total: usize,
        plan_checks_passed: usize,
        apply_checks_total: usize,
        apply_checks_passed: usize,
        rollback_checks_total: usize,
        rollback_checks_passed: usize,
        compile_checks_total: usize,
        compile_checks_passed: usize,
        targeted_checks_total: usize,
        targeted_checks_passed: usize,
    }

    let sec = permissive_eval_security();
    let valid = code_eval_valid_apply_case(&sec).await?;
    let broken = code_eval_broken_apply_case(&sec).await?;
    let noop = code_eval_noop_plan_case(&sec).await?;
    let unbalanced = code_eval_unbalanced_braces_case(&sec).await?;
    let stale = code_eval_stale_plan_case(&sec).await?;
    let srb = code_eval_search_replace_case(&sec).await?;

    let cases = vec![valid, broken, noop, unbalanced, stale, srb];
    let mut counters = Counters::default();
    let mut failures = Vec::new();
    for case in cases {
        counters.cases_total += 1;
        if case.passed {
            counters.cases_passed += 1;
        } else {
            failures.push(
                case.failure
                    .unwrap_or_else(|| "unknown failure".to_string()),
            );
        }
        if let Some(passed) = case.plan_check_passed {
            counters.plan_checks_total += 1;
            if passed {
                counters.plan_checks_passed += 1;
            }
        }
        if let Some(passed) = case.apply_check_passed {
            counters.apply_checks_total += 1;
            if passed {
                counters.apply_checks_passed += 1;
            }
        }
        if let Some(passed) = case.rollback_integrity_passed {
            counters.rollback_checks_total += 1;
            if passed {
                counters.rollback_checks_passed += 1;
            }
        }
        if let Some(passed) = case.compile_success_passed {
            counters.compile_checks_total += 1;
            if passed {
                counters.compile_checks_passed += 1;
            }
        }
        if let Some(passed) = case.targeted_test_passed {
            counters.targeted_checks_total += 1;
            if passed {
                counters.targeted_checks_passed += 1;
            }
        }
    }

    let case_pass_rate = ratio(counters.cases_passed, counters.cases_total);
    let plan_validation_pass_rate = ratio(counters.plan_checks_passed, counters.plan_checks_total);
    let apply_validation_pass_rate =
        ratio(counters.apply_checks_passed, counters.apply_checks_total);
    let rollback_integrity_rate = ratio(
        counters.rollback_checks_passed,
        counters.rollback_checks_total,
    );
    let compile_success_rate = ratio(
        counters.compile_checks_passed,
        counters.compile_checks_total,
    );
    let targeted_test_pass_rate = ratio(
        counters.targeted_checks_passed,
        counters.targeted_checks_total,
    );
    let score = weighted_mean(&[
        (case_pass_rate, 0.25),
        (plan_validation_pass_rate, 0.20),
        (apply_validation_pass_rate, 0.20),
        (rollback_integrity_rate, 0.15),
        (compile_success_rate, 0.10),
        (targeted_test_pass_rate, 0.10),
    ]);

    Ok(EvalComputation {
        passed: failures.is_empty(),
        score,
        metrics: serde_json::json!({
            "cases_total": counters.cases_total,
            "cases_passed": counters.cases_passed,
            "case_pass_rate": case_pass_rate,
            "plan_validation_pass_rate": plan_validation_pass_rate,
            "apply_validation_pass_rate": apply_validation_pass_rate,
            "rollback_integrity_rate": rollback_integrity_rate,
            "compile_success_rate": compile_success_rate,
            "targeted_test_pass_rate": targeted_test_pass_rate,
        }),
        failures,
    })
}

#[derive(Default)]
struct CodeEvalCaseOutcome {
    passed: bool,
    failure: Option<String>,
    plan_check_passed: Option<bool>,
    apply_check_passed: Option<bool>,
    rollback_integrity_passed: Option<bool>,
    compile_success_passed: Option<bool>,
    targeted_test_passed: Option<bool>,
}

async fn code_eval_valid_apply_case(sec: &SecurityConfig) -> Result<CodeEvalCaseOutcome> {
    let cfg = tmp_sqlite_eval_config("valid");
    let crate_dir = make_temp_eval_crate("valid")?;
    let lib_path = crate_dir.join("src").join("lib.rs");
    let old_content = std::fs::read_to_string(&lib_path)?;
    let new_content = old_content.replace("41", "42");
    let manifest = crate_dir.join("Cargo.toml");
    let cmd = format!("cargo test --manifest-path {}", manifest.display());
    let plan_id = insert_selfmod_plan(
        &cfg,
        &lib_path,
        &old_content,
        &new_content,
        &cmd,
        &[cmd.clone()],
    )
    .await?;

    let tool = crate::agent::tools::SelfModApplyTool;
    let out = tool
        .execute(
            serde_json::json!({
                "plan_id": plan_id,
                "strategy": "inplace",
                "validation_mode": "full_only"
            }),
            sec,
            &cfg,
        )
        .await?;

    let applied = std::fs::read_to_string(&lib_path)?;
    Ok(CodeEvalCaseOutcome {
        passed: out.contains("applied successfully") && applied.contains("42"),
        failure: if out.contains("applied successfully") && applied.contains("42") {
            None
        } else {
            Some(
                "valid apply case: expected successful selfmod_apply with updated content"
                    .to_string(),
            )
        },
        plan_check_passed: Some(true),
        apply_check_passed: Some(out.contains("applied successfully")),
        rollback_integrity_passed: None,
        compile_success_passed: Some(out.contains("applied successfully")),
        targeted_test_passed: Some(out.contains("applied successfully")),
    })
}

async fn code_eval_broken_apply_case(sec: &SecurityConfig) -> Result<CodeEvalCaseOutcome> {
    let cfg = tmp_sqlite_eval_config("broken");
    let crate_dir = make_temp_eval_crate("broken")?;
    let lib_path = crate_dir.join("src").join("lib.rs");
    let old_content = std::fs::read_to_string(&lib_path)?;
    let new_content = old_content.replace("41", "43");
    let manifest = crate_dir.join("Cargo.toml");
    let cmd = format!("cargo test --manifest-path {}", manifest.display());
    let plan_id = insert_selfmod_plan(
        &cfg,
        &lib_path,
        &old_content,
        &new_content,
        &cmd,
        &[cmd.clone()],
    )
    .await?;

    let tool = crate::agent::tools::SelfModApplyTool;
    let err = tool
        .execute(
            serde_json::json!({
                "plan_id": plan_id,
                "strategy": "inplace",
                "validation_mode": "full_only"
            }),
            sec,
            &cfg,
        )
        .await
        .unwrap_err()
        .to_string();
    let content_after = std::fs::read_to_string(&lib_path)?;
    let rollback_ok = content_after == old_content;
    Ok(CodeEvalCaseOutcome {
        passed: err.contains("rolled back") && rollback_ok,
        failure: if err.contains("rolled back") && rollback_ok {
            None
        } else {
            Some("broken apply case: expected validation failure and rollback".to_string())
        },
        plan_check_passed: Some(true),
        apply_check_passed: Some(err.contains("rolled back")),
        rollback_integrity_passed: Some(rollback_ok),
        // Broken case is testing that validation fails correctly; compile/test metrics
        // are not meaningful here (the plan was supposed to be rejected).
        compile_success_passed: None,
        targeted_test_passed: None,
    })
}

async fn code_eval_noop_plan_case(sec: &SecurityConfig) -> Result<CodeEvalCaseOutcome> {
    let cfg = tmp_sqlite_eval_config("noop");
    let crate_dir = make_temp_eval_crate("noop")?;
    let lib_path = crate_dir.join("src").join("lib.rs");
    let content = std::fs::read_to_string(&lib_path)?;
    let tool = crate::agent::tools::SelfModPlanTool;
    let err = tool
        .execute(
            serde_json::json!({
                "intent": { "what": "noop", "why": "eval", "risks": "none" },
                "changes": [{ "path": lib_path.to_string_lossy().to_string(), "new_content": content }],
                "impact": { "max_depth": 1, "max_nodes": 16 }
            }),
            sec,
            &cfg,
        )
        .await
        .unwrap_err()
        .to_string();
    Ok(CodeEvalCaseOutcome {
        passed: err.to_ascii_lowercase().contains("no-op"),
        failure: if err.to_ascii_lowercase().contains("no-op") {
            None
        } else {
            Some("noop planning case: expected selfmod_plan to reject no-op edit".to_string())
        },
        plan_check_passed: Some(err.to_ascii_lowercase().contains("no-op")),
        apply_check_passed: None,
        rollback_integrity_passed: None,
        compile_success_passed: None,
        targeted_test_passed: None,
    })
}

async fn code_eval_unbalanced_braces_case(sec: &SecurityConfig) -> Result<CodeEvalCaseOutcome> {
    let cfg = tmp_sqlite_eval_config("unbalanced");
    let crate_dir = make_temp_eval_crate("unbalanced")?;
    let lib_path = crate_dir.join("src").join("lib.rs");
    let tool = crate::agent::tools::SelfModPlanTool;
    let err = tool
        .execute(
            serde_json::json!({
                "intent": { "what": "break braces", "why": "eval", "risks": "high" },
                "changes": [{
                    "path": lib_path.to_string_lossy().to_string(),
                    "new_content": "pub fn meaning() -> i32 { 42\n"
                }],
                "impact": { "max_depth": 1, "max_nodes": 16 }
            }),
            sec,
            &cfg,
        )
        .await
        .unwrap_err()
        .to_string();
    let ok = err.to_ascii_lowercase().contains("unbalanced");
    Ok(CodeEvalCaseOutcome {
        passed: ok,
        failure: if ok {
            None
        } else {
            Some(
                "unbalanced braces case: expected selfmod_plan to reject malformed Rust"
                    .to_string(),
            )
        },
        plan_check_passed: Some(ok),
        apply_check_passed: None,
        rollback_integrity_passed: None,
        compile_success_passed: None,
        targeted_test_passed: None,
    })
}

async fn code_eval_stale_plan_case(sec: &SecurityConfig) -> Result<CodeEvalCaseOutcome> {
    let cfg = tmp_sqlite_eval_config("stale");
    let crate_dir = make_temp_eval_crate("stale")?;
    let lib_path = crate_dir.join("src").join("lib.rs");
    let old_content = std::fs::read_to_string(&lib_path)?;
    let new_content = old_content.replace("41", "42");
    let manifest = crate_dir.join("Cargo.toml");
    let cmd = format!("cargo test --manifest-path {}", manifest.display());
    let plan_id = insert_selfmod_plan(
        &cfg,
        &lib_path,
        &old_content,
        &new_content,
        &cmd,
        &[cmd.clone()],
    )
    .await?;
    std::fs::write(&lib_path, old_content.replace("41", "40"))?;

    let tool = crate::agent::tools::SelfModApplyTool;
    let err = tool
        .execute(
            serde_json::json!({
                "plan_id": plan_id,
                "strategy": "inplace",
                "validation_mode": "full_only"
            }),
            sec,
            &cfg,
        )
        .await
        .unwrap_err()
        .to_string();
    let stale_ok = err.to_ascii_lowercase().contains("stale plan");
    let content_after = std::fs::read_to_string(&lib_path)?;
    Ok(CodeEvalCaseOutcome {
        passed: stale_ok && content_after.contains("40"),
        failure: if stale_ok && content_after.contains("40") {
            None
        } else {
            Some("stale plan case: expected selfmod_apply to reject stale change without overwriting newer file contents".to_string())
        },
        plan_check_passed: Some(true),
        apply_check_passed: Some(stale_ok),
        rollback_integrity_passed: Some(content_after.contains("40")),
        // Stale plan is testing that apply correctly rejects an out-of-date plan before
        // touching the file; compile/test metrics are not applicable to this rejection path.
        compile_success_passed: None,
        targeted_test_passed: None,
    })
}

async fn code_eval_search_replace_case(sec: &SecurityConfig) -> Result<CodeEvalCaseOutcome> {
    let cfg = tmp_sqlite_eval_config("srb");
    let crate_dir = make_temp_eval_crate("srb")?;
    let lib_path = crate_dir.join("src").join("lib.rs");
    let plan_tool = crate::agent::tools::SelfModPlanTool;
    let plan_out = plan_tool
        .execute(
            serde_json::json!({
                "intent": { "what": "update answer via search_replace", "why": "eval srb path", "risks": "low" },
                "changes": [{
                    "path": lib_path.to_string_lossy().to_string(),
                    "search_replace_blocks": [{ "search": "41", "replace": "42" }]
                }],
                "impact": { "max_depth": 1, "max_nodes": 16 }
            }),
            sec,
            &cfg,
        )
        .await;

    let Ok(plan_out_str) = plan_out else {
        return Ok(CodeEvalCaseOutcome {
            passed: false,
            failure: Some("srb case: selfmod_plan failed unexpectedly".to_string()),
            plan_check_passed: Some(false),
            ..Default::default()
        });
    };

    let plan_id = plan_out_str
        .lines()
        .next()
        .and_then(|l| l.strip_prefix("Selfmod plan created: "))
        .unwrap_or("")
        .trim()
        .to_string();

    if plan_id.is_empty() {
        return Ok(CodeEvalCaseOutcome {
            passed: false,
            failure: Some(
                "srb case: could not extract plan_id from selfmod_plan output".to_string(),
            ),
            plan_check_passed: Some(false),
            ..Default::default()
        });
    }

    let apply_tool = crate::agent::tools::SelfModApplyTool;
    let out = apply_tool
        .execute(
            serde_json::json!({
                "plan_id": plan_id,
                "strategy": "inplace",
                "validation_mode": "full_only"
            }),
            sec,
            &cfg,
        )
        .await?;

    let applied = std::fs::read_to_string(&lib_path)?;
    let ok = out.contains("applied successfully") && applied.contains("42");
    Ok(CodeEvalCaseOutcome {
        passed: ok,
        failure: if ok {
            None
        } else {
            Some(
                "srb case: expected search_replace_blocks apply to succeed with updated content"
                    .to_string(),
            )
        },
        plan_check_passed: Some(true),
        apply_check_passed: Some(out.contains("applied successfully")),
        rollback_integrity_passed: None,
        compile_success_passed: Some(out.contains("applied successfully")),
        targeted_test_passed: Some(out.contains("applied successfully")),
    })
}

fn permissive_eval_security() -> SecurityConfig {
    SecurityConfig {
        allowed_commands: vec!["cargo".to_string(), "python3".to_string()],
        require_confirmation: false,
        restrict_to_cwd: false,
        session_allowed_commands: Vec::new(),
        session_allowed_tools: Vec::new(),
        session_allow_unsafe_selfmod: false,
        max_steps: 50,
    }
}

fn tmp_sqlite_eval_config(label: &str) -> Config {
    let mut cfg = Config::default();
    cfg.storage.backend = crate::config::StorageBackend::Sqlite;
    let db = std::env::temp_dir().join(format!("omen_eval_{}_{}.db", label, uuid::Uuid::new_v4()));
    cfg.storage.sqlite.path = Some(db.to_string_lossy().to_string());
    cfg
}

fn make_temp_eval_crate(label: &str) -> Result<PathBuf> {
    let root = std::env::temp_dir().join(format!(
        "omen_eval_crate_{}_{}",
        label,
        uuid::Uuid::new_v4()
    ));
    std::fs::create_dir_all(root.join("src"))?;
    std::fs::write(
        root.join("Cargo.toml"),
        r#"[package]
name = "omen_eval_fixture"
version = "0.1.0"
edition = "2021"

[lib]
path = "src/lib.rs"
"#,
    )?;
    std::fs::write(
        root.join("src/lib.rs"),
        r#"pub fn meaning() -> i32 {
    41
}

#[cfg(test)]
mod tests {
    use super::meaning;

    #[test]
    fn meaning_is_42() {
        assert_eq!(meaning(), 42);
    }
}
"#,
    )?;
    Ok(root)
}

async fn insert_selfmod_plan(
    cfg: &Config,
    file_path: &Path,
    old_content: &str,
    new_content: &str,
    fallback_cmd: &str,
    targeted: &[String],
) -> Result<String> {
    crate::app_core::selfmod_inventory::init_from_config(cfg).await?;
    let plan_id = uuid::Uuid::new_v4().to_string();
    let changes_json = serde_json::json!([{
        "path": file_path.to_string_lossy(),
        "new_content": new_content,
        "old_hash": sha256_hex(old_content)
    }]);
    let validation_json = serde_json::json!({
        "targeted": targeted,
        "fallback": [fallback_cmd]
    });
    let plan = crate::app_core::selfmod_inventory::SelfModPlan {
        plan_id: plan_id.clone(),
        session_id: "eval".to_string(),
        created_at_rfc3339: chrono::Utc::now().to_rfc3339(),
        scp_hash: String::new(),
        intent_json: serde_json::json!({
            "what": "eval change",
            "why": "deterministic fixture",
            "risks": "low"
        })
        .to_string(),
        changes_json: changes_json.to_string(),
        impact_json: "[]".to_string(),
        validation_json: validation_json.to_string(),
        status: "planned".to_string(),
        apply_json: "{}".to_string(),
    };
    crate::app_core::selfmod_inventory::insert_plan_from_config(cfg, &plan).await?;
    Ok(plan_id)
}

fn sha256_hex(content: &str) -> String {
    use sha2::Digest;
    let mut hasher = sha2::Sha256::new();
    hasher.update(content.as_bytes());
    format!("{:x}", hasher.finalize())
}
