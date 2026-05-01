use anyhow::Result;
use std::collections::BTreeMap;
use std::path::Path;

use crate::config::Config;

use super::artifacts::{
    make_run_id, path_relative_to_repo_root, run_dir, search_run_dir, suite_run_dir,
    suite_search_run_dir, write_json,
};
use super::catalog::{EvalId, SuiteId};
use super::runner::run_eval;
use super::suite::run_eval_suite;
use super::{
    EvalSearchSummary, EvalSearchTrialSummary, EvalSuiteSearchSummary, EvalSuiteSearchTrialSummary,
    RunEvalOptions, RunSuiteOptions,
};

fn set_json_dot_path(
    root: &mut serde_json::Value,
    key: &str,
    value: serde_json::Value,
) -> Result<()> {
    let mut cur = root;
    let parts: Vec<&str> = key
        .split('.')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect();
    if parts.is_empty() {
        anyhow::bail!("Override key is empty");
    }
    for (i, part) in parts.iter().enumerate() {
        let is_last = i == parts.len() - 1;
        let obj = cur.as_object_mut().ok_or_else(|| {
            anyhow::anyhow!("Override path '{}' does not point at an object", key)
        })?;
        if is_last {
            if !obj.contains_key(*part) {
                anyhow::bail!(
                    "Unknown override key '{}': object has no field '{}'",
                    key,
                    part
                );
            }
            obj.insert(part.to_string(), value);
            return Ok(());
        }
        let Some(next) = obj.get_mut(*part) else {
            anyhow::bail!("Unknown override key '{}': missing '{}'", key, part);
        };
        cur = next;
    }
    Ok(())
}

fn apply_config_overrides(
    base: &Config,
    overrides: &BTreeMap<String, serde_json::Value>,
) -> Result<Config> {
    let mut v = serde_json::to_value(base)?;
    for (k, val) in overrides {
        set_json_dot_path(&mut v, k, val.clone())?;
    }
    let out: Config = serde_json::from_value(v)?;
    Ok(out)
}

fn parse_variants_file(bytes: &[u8]) -> Result<Vec<BTreeMap<String, serde_json::Value>>> {
    let val: serde_yaml::Value = serde_yaml::from_slice(bytes)?;
    let seq = val
        .as_sequence()
        .ok_or_else(|| anyhow::anyhow!("variants file must be a YAML/JSON list"))?;
    let mut out: Vec<BTreeMap<String, serde_json::Value>> = Vec::new();
    for item in seq {
        let map = item
            .as_mapping()
            .ok_or_else(|| anyhow::anyhow!("each variant must be a mapping/object"))?;
        let mut overrides_yaml: Option<&serde_yaml::Value> = None;
        for (k, v) in map {
            if k.as_str() == Some("overrides") {
                overrides_yaml = Some(v);
                break;
            }
        }
        let overrides_map = if let Some(ov) = overrides_yaml {
            ov.as_mapping()
                .ok_or_else(|| anyhow::anyhow!("variant.overrides must be a mapping/object"))?
                .clone()
        } else {
            map.clone()
        };

        let mut overrides: BTreeMap<String, serde_json::Value> = BTreeMap::new();
        for (k, v) in &overrides_map {
            let Some(k) = k.as_str() else {
                anyhow::bail!("override keys must be strings (dot paths)");
            };
            overrides.insert(k.to_string(), serde_json::to_value(v)?);
        }
        out.push(overrides);
    }
    Ok(out)
}

pub async fn run_variant_search(
    eval_id: EvalId,
    config: &Config,
    variants_file: &Path,
    max_trials: usize,
    concurrency: usize,
    target_score: f64,
) -> Result<EvalSearchSummary> {
    let search_run_id = make_run_id();
    let started_at = chrono::Utc::now().to_rfc3339();
    let eval_id_str = eval_id.as_str().to_string();

    let bytes = tokio::fs::read(variants_file).await?;
    let variants = parse_variants_file(&bytes)?;
    let variants = variants.into_iter().take(max_trials).collect::<Vec<_>>();

    let mut trials: Vec<EvalSearchTrialSummary> = Vec::new();
    let mut winner_run_id: Option<String> = None;
    let mut best_score: f64 = f64::NEG_INFINITY;
    let concurrency_used = concurrency.max(1).min(1);

    for overrides in variants {
        let cfg = apply_config_overrides(config, &overrides)?;
        let variant = serde_json::json!({ "overrides": overrides });
        let opts = RunEvalOptions {
            strict: false,
            analyze: false,
            notes: Some(format!("variant_search run_id={}", search_run_id)),
            variant: Some(variant),
            update_latest_pointer: false,
        };
        let (result, _analysis, _ok) = run_eval(eval_id, &cfg, opts).await?;

        let result_path = run_dir(&eval_id_str, &result.run_id).join("result.json");
        trials.push(EvalSearchTrialSummary {
            run_id: result.run_id.clone(),
            passed: result.passed,
            score: result.score,
            result_path: path_relative_to_repo_root(&result_path),
        });

        if result.passed && result.score >= target_score {
            winner_run_id = Some(result.run_id.clone());
            break;
        }
        if result.passed && result.score > best_score {
            best_score = result.score;
            winner_run_id = Some(result.run_id.clone());
        }
    }

    let summary = EvalSearchSummary {
        version: "1".to_string(),
        eval_id: eval_id_str,
        run_id: search_run_id.clone(),
        started_at_rfc3339: started_at,
        finished_at_rfc3339: chrono::Utc::now().to_rfc3339(),
        max_trials,
        concurrency: concurrency_used,
        target_score,
        trials,
        winner_run_id,
    };
    write_json(
        &search_run_dir(&search_run_id).join("search.json"),
        &summary,
    )
    .await?;
    Ok(summary)
}

pub async fn run_suite_search(
    suite_id: SuiteId,
    config: &Config,
    variants_file: &Path,
    max_trials: usize,
    concurrency: usize,
    target_score: f64,
) -> Result<EvalSuiteSearchSummary> {
    let search_run_id = make_run_id();
    let started_at = chrono::Utc::now().to_rfc3339();
    let bytes = tokio::fs::read(variants_file).await?;
    let variants = parse_variants_file(&bytes)?;
    let variants = variants.into_iter().take(max_trials).collect::<Vec<_>>();
    let concurrency_used = concurrency.max(1).min(1);

    let mut trials = Vec::new();
    let mut winner_run_id = None;
    let mut best_score = f64::NEG_INFINITY;

    for overrides in variants {
        let cfg = apply_config_overrides(config, &overrides)?;
        let summary = run_eval_suite(
            suite_id,
            &cfg,
            RunSuiteOptions {
                strict: false,
                analyze: false,
                notes: Some(format!("suite_search run_id={}", search_run_id)),
            },
        )
        .await?;

        let suite_path = suite_run_dir(&summary.suite_id, &summary.run_id).join("suite.json");
        trials.push(EvalSuiteSearchTrialSummary {
            suite_run_id: summary.run_id.clone(),
            passed: summary.passed,
            score: summary.score,
            suite_path: path_relative_to_repo_root(&suite_path),
        });

        if summary.passed && summary.score >= target_score {
            winner_run_id = Some(summary.run_id.clone());
            break;
        }
        if summary.passed && summary.score > best_score {
            best_score = summary.score;
            winner_run_id = Some(summary.run_id.clone());
        }
    }

    let out = EvalSuiteSearchSummary {
        version: "1".to_string(),
        suite_id: suite_id.as_str().to_string(),
        run_id: search_run_id.clone(),
        started_at_rfc3339: started_at,
        finished_at_rfc3339: chrono::Utc::now().to_rfc3339(),
        max_trials,
        concurrency: concurrency_used,
        target_score,
        trials,
        winner_run_id,
    };
    write_json(
        &suite_search_run_dir(suite_id.as_str(), &search_run_id).join("search.json"),
        &out,
    )
    .await?;
    Ok(out)
}
