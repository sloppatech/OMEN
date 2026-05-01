use serde::{Deserialize, Serialize};

use super::EvalExecutionMode;

pub(crate) const HISTORY_VERSION: &str = "1";
pub(crate) const RECENT_TREND_WINDOW: usize = 5;
pub(crate) const BASELINE_TREND_WINDOW: usize = 20;
pub(crate) const MAX_PERSISTED_LESSONS: usize = 50;
pub(crate) const MAX_INJECTED_LESSONS: usize = 8;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LatestEvalPointer {
    pub eval_id: String,
    pub run_id: String,
    pub result_path: String,
    pub analysis_path: Option<String>,
    pub updated_at_rfc3339: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvalResult {
    pub version: String,
    pub scoring_version: String,
    pub eval_id: String,
    pub run_id: String,
    pub started_at_rfc3339: String,
    pub finished_at_rfc3339: String,
    pub code_revision: String,
    pub cwd_canonical: String,
    pub model_id: String,
    pub config_snapshot: String,
    pub notes: Option<String>,
    #[serde(default)]
    pub execution_mode: EvalExecutionMode,
    #[serde(default)]
    pub capability: String,
    #[serde(default = "default_gating_true")]
    pub gating: bool,
    pub passed: bool,
    pub score: f64,
    pub metrics: serde_json::Value,
    pub failures: Vec<String>,
    pub artifacts: serde_json::Value,
    pub variant: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvalAnalysis {
    pub version: String,
    pub eval_id: String,
    pub run_id: String,
    pub summary: String,
    pub root_causes: Vec<String>,
    pub next_steps: Vec<String>,
    pub remember: Vec<String>,
    #[serde(default)]
    pub trend: Option<EvalTrend>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvalComputation {
    pub passed: bool,
    pub score: f64,
    pub metrics: serde_json::Value,
    pub failures: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct RunEvalOptions {
    pub strict: bool,
    pub analyze: bool,
    pub notes: Option<String>,
    pub variant: Option<serde_json::Value>,
    pub update_latest_pointer: bool,
}

#[derive(Debug, Clone, Default)]
pub struct RunSuiteOptions {
    pub strict: bool,
    pub analyze: bool,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvalSearchTrialSummary {
    pub run_id: String,
    pub passed: bool,
    pub score: f64,
    pub result_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvalSearchSummary {
    pub version: String,
    pub eval_id: String,
    pub run_id: String,
    pub started_at_rfc3339: String,
    pub finished_at_rfc3339: String,
    pub max_trials: usize,
    pub concurrency: usize,
    pub target_score: f64,
    pub trials: Vec<EvalSearchTrialSummary>,
    pub winner_run_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvalSuiteMemberRunSummary {
    pub eval_id: String,
    pub run_id: String,
    pub passed: bool,
    pub score: f64,
    pub weight: f64,
    pub required: bool,
    pub contribute_to_score: bool,
    pub result_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvalSuiteSummary {
    pub version: String,
    pub suite_id: String,
    pub run_id: String,
    pub started_at_rfc3339: String,
    pub finished_at_rfc3339: String,
    pub passed: bool,
    pub score: f64,
    pub members: Vec<EvalSuiteMemberRunSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvalSuiteSearchTrialSummary {
    pub suite_run_id: String,
    pub passed: bool,
    pub score: f64,
    pub suite_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvalSuiteSearchSummary {
    pub version: String,
    pub suite_id: String,
    pub run_id: String,
    pub started_at_rfc3339: String,
    pub finished_at_rfc3339: String,
    pub max_trials: usize,
    pub concurrency: usize,
    pub target_score: f64,
    pub trials: Vec<EvalSuiteSearchTrialSummary>,
    pub winner_run_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvalHistoryPoint {
    pub version: String,
    pub eval_id: String,
    pub run_id: String,
    pub scoring_version: String,
    pub finished_at_rfc3339: String,
    pub passed: bool,
    pub score: f64,
    pub execution_mode: EvalExecutionMode,
    pub capability: String,
    pub gating: bool,
    pub result_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CognitionLesson {
    pub lesson_id: String,
    pub source_kind: String,
    pub source_id: String,
    pub source_run_id: String,
    pub text: String,
    pub updated_at_rfc3339: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvalTrend {
    pub sample_count: usize,
    pub recent_window: usize,
    pub baseline_window: usize,
    pub recent_mean: f64,
    pub baseline_mean: f64,
    pub delta: f64,
    pub slope: f64,
    pub status: EvalTrendStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvalTrendStatus {
    Improving,
    Flat,
    Regressing,
    InsufficientHistory,
}

impl EvalTrendStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Improving => "improving",
            Self::Flat => "flat",
            Self::Regressing => "regressing",
            Self::InsufficientHistory => "insufficient_history",
        }
    }
}

fn default_gating_true() -> bool {
    true
}
