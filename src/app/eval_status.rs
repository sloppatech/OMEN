use crate::evals::{EvalAnalysis, EvalResult, LatestEvalPointer};
use std::time::{Duration, Instant};

use super::App;

#[derive(Debug, Default)]
pub(crate) struct EvalCache {
    last_loaded_at: Option<Instant>,
    last_show_health: bool,
    dirty: bool,
    ptr: Option<LatestEvalPointer>,
    result: Option<EvalResult>,
    analysis: Option<EvalAnalysis>,
}

impl EvalCache {
    fn should_reload(&self) -> bool {
        if self.dirty {
            return true;
        }
        let Some(ts) = self.last_loaded_at else {
            return true;
        };
        ts.elapsed() >= Duration::from_secs(2)
    }
}

pub(crate) fn mark_dirty(app: &mut App) {
    app.eval_cache.dirty = true;
}

pub async fn sync_latest_eval(app: &mut App) {
    let show_health = app.pane_layout.show_health;
    if !show_health {
        if app.eval_cache.last_show_health {
            app.ui_state.latest_eval_id = None;
            app.ui_state.latest_eval_run_id = None;
            app.ui_state.latest_eval_passed = None;
            app.ui_state.latest_eval_score = None;
            app.ui_state.latest_eval_updated_at = None;
            app.ui_state.latest_eval_summary = None;
            app.ui_state.latest_eval_trend_status = None;
            app.ui_state.latest_eval_sample_count = None;
            app.ui_state.latest_eval_result_path = None;
            app.ui_state.latest_eval_analysis_path = None;
        }
        app.eval_cache.last_show_health = false;
        return;
    }

    if !app.eval_cache.last_show_health {
        app.eval_cache.dirty = true;
    }
    app.eval_cache.last_show_health = true;

    if app.eval_cache.should_reload() {
        let ptr = crate::evals::load_latest_pointer().await;
        let (result, analysis) = if let Some(ref p) = ptr {
            (
                crate::evals::load_result_from_pointer(p).await,
                crate::evals::load_analysis_from_pointer(p).await,
            )
        } else {
            (None, None)
        };

        app.eval_cache.ptr = ptr;
        app.eval_cache.result = result;
        app.eval_cache.analysis = analysis;
        app.eval_cache.last_loaded_at = Some(Instant::now());
        app.eval_cache.dirty = false;
    }

    if let Some(ref ptr) = app.eval_cache.ptr {
        app.ui_state.latest_eval_id = Some(ptr.eval_id.clone());
        app.ui_state.latest_eval_run_id = Some(ptr.run_id.clone());
        app.ui_state.latest_eval_updated_at = Some(ptr.updated_at_rfc3339.clone());
        app.ui_state.latest_eval_result_path = Some(ptr.result_path.clone());
        app.ui_state.latest_eval_analysis_path = ptr.analysis_path.clone();
    } else {
        app.ui_state.latest_eval_id = None;
        app.ui_state.latest_eval_run_id = None;
        app.ui_state.latest_eval_updated_at = None;
        app.ui_state.latest_eval_trend_status = None;
        app.ui_state.latest_eval_sample_count = None;
        app.ui_state.latest_eval_result_path = None;
        app.ui_state.latest_eval_analysis_path = None;
    }

    if let Some(ref result) = app.eval_cache.result {
        app.ui_state.latest_eval_passed = Some(result.passed);
        app.ui_state.latest_eval_score = Some(result.score);
    } else {
        app.ui_state.latest_eval_passed = None;
        app.ui_state.latest_eval_score = None;
    }

    if let Some(ref analysis) = app.eval_cache.analysis {
        app.ui_state.latest_eval_summary = Some(analysis.summary.clone());
        app.ui_state.latest_eval_trend_status = analysis
            .trend
            .as_ref()
            .map(|trend| trend.status.as_str().to_string());
        app.ui_state.latest_eval_sample_count =
            analysis.trend.as_ref().map(|trend| trend.sample_count);
    } else {
        app.ui_state.latest_eval_summary = None;
        app.ui_state.latest_eval_trend_status = None;
        app.ui_state.latest_eval_sample_count = None;
    }
}
