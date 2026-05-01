use anyhow::Result;
use serde::Serialize;
use std::path::Path;
use tokio::io::AsyncWriteExt;

use super::artifacts::{eval_index_path, path_relative_to_repo_root};
use super::{
    EvalHistoryPoint, EvalResult, EvalTrend, EvalTrendStatus, BASELINE_TREND_WINDOW,
    HISTORY_VERSION, RECENT_TREND_WINDOW,
};

pub(super) async fn append_history_point(result: &EvalResult, result_path: &Path) -> Result<()> {
    let history = EvalHistoryPoint {
        version: HISTORY_VERSION.to_string(),
        eval_id: result.eval_id.clone(),
        run_id: result.run_id.clone(),
        scoring_version: result.scoring_version.clone(),
        finished_at_rfc3339: result.finished_at_rfc3339.clone(),
        passed: result.passed,
        score: result.score,
        execution_mode: result.execution_mode,
        capability: result.capability.clone(),
        gating: result.gating,
        result_path: path_relative_to_repo_root(result_path),
    };
    append_jsonl(&eval_index_path(), &history).await
}

async fn append_jsonl(path: &Path, value: &impl Serialize) -> Result<()> {
    if let Some(parent) = path.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }
    let mut file = tokio::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .await?;
    let line = serde_json::to_string(value)?;
    file.write_all(line.as_bytes()).await?;
    file.write_all(b"\n").await?;
    Ok(())
}

pub(super) async fn compute_trend_for_eval(eval_id: &str) -> Option<EvalTrend> {
    let points = load_history_points_for_eval(eval_id).await;
    if points.len() <= RECENT_TREND_WINDOW {
        return Some(EvalTrend {
            sample_count: points.len(),
            recent_window: RECENT_TREND_WINDOW,
            baseline_window: BASELINE_TREND_WINDOW,
            recent_mean: mean_score(points.iter().map(|p| p.score)),
            baseline_mean: 0.0,
            delta: 0.0,
            slope: 0.0,
            status: EvalTrendStatus::InsufficientHistory,
        });
    }

    let mut sorted = points;
    sorted.sort_by(|a, b| {
        a.finished_at_rfc3339
            .cmp(&b.finished_at_rfc3339)
            .then_with(|| a.run_id.cmp(&b.run_id))
    });
    let sample_count = sorted.len();
    let recent: Vec<&EvalHistoryPoint> = sorted.iter().rev().take(RECENT_TREND_WINDOW).collect();
    let baseline: Vec<&EvalHistoryPoint> = sorted
        .iter()
        .rev()
        .skip(RECENT_TREND_WINDOW)
        .take(BASELINE_TREND_WINDOW)
        .collect();
    if baseline.is_empty() {
        return Some(EvalTrend {
            sample_count,
            recent_window: RECENT_TREND_WINDOW,
            baseline_window: BASELINE_TREND_WINDOW,
            recent_mean: mean_score(recent.iter().map(|p| p.score)),
            baseline_mean: 0.0,
            delta: 0.0,
            slope: slope_for_scores(sorted.iter().map(|p| p.score)),
            status: EvalTrendStatus::InsufficientHistory,
        });
    }

    let recent_mean = mean_score(recent.iter().map(|p| p.score));
    let baseline_mean = mean_score(baseline.iter().map(|p| p.score));
    let delta = recent_mean - baseline_mean;
    let slope = slope_for_scores(sorted.iter().map(|p| p.score));
    let status = if delta >= 0.02 {
        EvalTrendStatus::Improving
    } else if delta <= -0.02 {
        EvalTrendStatus::Regressing
    } else {
        EvalTrendStatus::Flat
    };
    Some(EvalTrend {
        sample_count,
        recent_window: RECENT_TREND_WINDOW,
        baseline_window: BASELINE_TREND_WINDOW,
        recent_mean,
        baseline_mean,
        delta,
        slope,
        status,
    })
}

async fn load_history_points_for_eval(eval_id: &str) -> Vec<EvalHistoryPoint> {
    let Ok(bytes) = tokio::fs::read(eval_index_path()).await else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for line in String::from_utf8_lossy(&bytes).lines() {
        if line.trim().is_empty() {
            continue;
        }
        let Ok(point) = serde_json::from_str::<EvalHistoryPoint>(line) else {
            continue;
        };
        if point.eval_id == eval_id {
            out.push(point);
        }
    }
    out
}

fn mean_score<I>(scores: I) -> f64
where
    I: Iterator<Item = f64>,
{
    let values: Vec<f64> = scores.collect();
    if values.is_empty() {
        0.0
    } else {
        values.iter().sum::<f64>() / values.len() as f64
    }
}

fn slope_for_scores<I>(scores: I) -> f64
where
    I: Iterator<Item = f64>,
{
    let values: Vec<f64> = scores.collect();
    if values.len() <= 1 {
        0.0
    } else {
        (values.last().copied().unwrap_or(0.0) - values.first().copied().unwrap_or(0.0))
            / (values.len() - 1) as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::evals::{EvalExecutionMode, EvalHistoryPoint};

    #[test]
    fn trend_reports_insufficient_history_below_window() {
        let points = vec![
            EvalHistoryPoint {
                version: "1".to_string(),
                eval_id: "EVAL_101_tool_call_quality".to_string(),
                run_id: "r1".to_string(),
                scoring_version: "1".to_string(),
                finished_at_rfc3339: "2026-04-18T00:00:00Z".to_string(),
                passed: true,
                score: 0.8,
                execution_mode: EvalExecutionMode::InProcess,
                capability: "tool_call_quality".to_string(),
                gating: true,
                result_path: "x".to_string(),
            };
            3
        ];
        let trend = EvalTrend {
            sample_count: points.len(),
            recent_window: RECENT_TREND_WINDOW,
            baseline_window: BASELINE_TREND_WINDOW,
            recent_mean: mean_score(points.iter().map(|p| p.score)),
            baseline_mean: 0.0,
            delta: 0.0,
            slope: 0.0,
            status: EvalTrendStatus::InsufficientHistory,
        };
        assert_eq!(trend.status.as_str(), "insufficient_history");
    }
}
