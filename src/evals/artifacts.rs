use anyhow::Result;
use serde::Serialize;
use std::path::{Path, PathBuf};
use tokio::io::AsyncWriteExt;

use super::{CognitionLesson, EvalAnalysis, EvalResult, LatestEvalPointer, MAX_INJECTED_LESSONS};

pub fn evals_root_dir() -> PathBuf {
    repo_root_dir().join(".omen").join("evals")
}

pub fn run_dir(eval_id: &str, run_id: &str) -> PathBuf {
    evals_root_dir().join(eval_id).join(run_id)
}

pub fn search_run_dir(search_run_id: &str) -> PathBuf {
    evals_root_dir().join("search").join(search_run_id)
}

pub fn suite_root_dir() -> PathBuf {
    evals_root_dir().join("suites")
}

pub fn suite_run_dir(suite_id: &str, run_id: &str) -> PathBuf {
    suite_root_dir().join(suite_id).join(run_id)
}

pub fn suite_search_run_dir(suite_id: &str, run_id: &str) -> PathBuf {
    suite_root_dir().join(suite_id).join("search").join(run_id)
}

pub fn eval_index_path() -> PathBuf {
    evals_root_dir().join("index.jsonl")
}

pub fn cognition_lessons_path() -> PathBuf {
    repo_root_dir()
        .join(".omen")
        .join("cognition")
        .join("lessons.json")
}

pub fn repo_root_dir() -> PathBuf {
    let out = std::process::Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .output();
    if let Ok(o) = out {
        if o.status.success() {
            if let Ok(s) = String::from_utf8(o.stdout) {
                let s = s.trim();
                if !s.is_empty() {
                    let p = PathBuf::from(s);
                    return p.canonicalize().unwrap_or(p);
                }
            }
        }
    }
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    cwd.canonicalize().unwrap_or(cwd)
}

pub async fn write_json(path: &Path, v: &impl Serialize) -> Result<()> {
    if let Some(parent) = path.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }
    let bytes = serde_json::to_vec_pretty(v)?;
    tokio::fs::write(path, bytes).await?;
    Ok(())
}

pub async fn load_latest_pointer() -> Option<LatestEvalPointer> {
    let path = evals_root_dir().join("latest.json");
    let Ok(bytes) = tokio::fs::read(path).await else {
        return None;
    };
    serde_json::from_slice::<LatestEvalPointer>(&bytes).ok()
}

pub async fn load_result_from_pointer(ptr: &LatestEvalPointer) -> Option<EvalResult> {
    let path = resolve_pointer_path(&ptr.result_path);
    let Ok(bytes) = tokio::fs::read(path).await else {
        return None;
    };
    serde_json::from_slice::<EvalResult>(&bytes).ok()
}

pub async fn load_analysis_from_pointer(ptr: &LatestEvalPointer) -> Option<EvalAnalysis> {
    let Some(ap) = ptr.analysis_path.as_ref() else {
        return None;
    };
    let path = resolve_pointer_path(ap);
    let Ok(bytes) = tokio::fs::read(path).await else {
        return None;
    };
    serde_json::from_slice::<EvalAnalysis>(&bytes).ok()
}

pub fn load_cognition_lessons_sync(limit: usize) -> Vec<CognitionLesson> {
    let path = cognition_lessons_path();
    let Ok(bytes) = std::fs::read(path) else {
        return Vec::new();
    };
    let Ok(mut lessons) = serde_json::from_slice::<Vec<CognitionLesson>>(&bytes) else {
        return Vec::new();
    };
    lessons.sort_by(|a, b| {
        b.updated_at_rfc3339
            .cmp(&a.updated_at_rfc3339)
            .then_with(|| a.lesson_id.cmp(&b.lesson_id))
    });
    lessons.truncate(limit.min(MAX_INJECTED_LESSONS));
    lessons
}

pub(crate) fn resolve_pointer_path(p: &str) -> PathBuf {
    let path = PathBuf::from(p);
    if path.is_absolute() {
        return path;
    }
    repo_root_dir().join(path)
}

pub(crate) fn path_relative_to_repo_root(path: &Path) -> String {
    let repo_root = repo_root_dir();
    if let Ok(stripped) = path.strip_prefix(&repo_root) {
        return stripped.to_string_lossy().to_string();
    }
    path.to_string_lossy().to_string()
}

pub fn make_run_id() -> String {
    let ts = chrono::Utc::now().format("%Y%m%d_%H%M%S").to_string();
    let suffix = uuid::Uuid::new_v4()
        .simple()
        .to_string()
        .chars()
        .take(8)
        .collect::<String>();
    format!("{}_pid{}_{}", ts, std::process::id(), suffix)
}

pub fn try_git_revision() -> String {
    let out = std::process::Command::new("git")
        .args(["rev-parse", "HEAD"])
        .output();
    if let Ok(o) = out {
        if o.status.success() {
            if let Ok(s) = String::from_utf8(o.stdout) {
                let s = s.trim();
                if !s.is_empty() {
                    return s.to_string();
                }
            }
        }
    }
    "unknown".to_string()
}

pub async fn append_audit_line(category: &str, entry: &str) {
    let Ok(dir) = crate::paths::health_logs_dir() else {
        return;
    };
    let path = dir.join("audit.jsonl");
    let line = serde_json::json!({
        "timestamp": chrono::Utc::now().to_rfc3339(),
        "category": category,
        "entry": entry,
    });
    let Ok(mut f) = tokio::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .await
    else {
        return;
    };
    let _ = f.write_all(format!("{}\n", line).as_bytes()).await;
}
