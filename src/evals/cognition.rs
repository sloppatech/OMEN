use anyhow::Result;
use std::collections::HashMap;

use super::artifacts::{cognition_lessons_path, write_json};
use super::{CognitionLesson, EvalAnalysis, MAX_PERSISTED_LESSONS};

pub(super) async fn persist_lessons_from_analysis(analysis: &EvalAnalysis) -> Result<()> {
    if analysis.remember.is_empty() {
        return Ok(());
    }

    let path = cognition_lessons_path();
    let mut existing = if let Ok(bytes) = tokio::fs::read(&path).await {
        serde_json::from_slice::<Vec<CognitionLesson>>(&bytes).unwrap_or_default()
    } else {
        Vec::new()
    };
    let mut by_id: HashMap<String, CognitionLesson> = existing
        .drain(..)
        .map(|lesson| (lesson.lesson_id.clone(), lesson))
        .collect();

    let now = chrono::Utc::now().to_rfc3339();
    for text in &analysis.remember {
        let normalized = normalize_lesson_text(text);
        if normalized.is_empty() {
            continue;
        }
        let lesson_id = lesson_id_for_text(&normalized);
        by_id.insert(
            lesson_id.clone(),
            CognitionLesson {
                lesson_id,
                source_kind: "eval".to_string(),
                source_id: analysis.eval_id.clone(),
                source_run_id: analysis.run_id.clone(),
                text: normalized,
                updated_at_rfc3339: now.clone(),
            },
        );
    }

    let mut lessons: Vec<CognitionLesson> = by_id.into_values().collect();
    lessons.sort_by(|a, b| {
        b.updated_at_rfc3339
            .cmp(&a.updated_at_rfc3339)
            .then_with(|| a.lesson_id.cmp(&b.lesson_id))
    });
    lessons.truncate(MAX_PERSISTED_LESSONS);
    write_json(&path, &lessons).await
}

/// Persist raw lesson strings into the cognition base under a given source label.
/// Used by the epistemic analyzer (ADR 0019 Phase 5.1) to inject audit-derived lessons.
pub async fn persist_raw_lessons(
    lessons: &[String],
    source_kind: &str,
    source_id: &str,
    run_id: &str,
) -> Result<()> {
    if lessons.is_empty() {
        return Ok(());
    }
    let analysis = EvalAnalysis {
        version: "1".to_string(),
        eval_id: source_id.to_string(),
        run_id: run_id.to_string(),
        summary: format!("{} lesson(s) from {}", lessons.len(), source_kind),
        root_causes: Vec::new(),
        next_steps: Vec::new(),
        remember: lessons.to_vec(),
        trend: None,
    };
    persist_lessons_from_analysis(&analysis).await
}

fn normalize_lesson_text(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn lesson_id_for_text(text: &str) -> String {
    use sha2::Digest;
    let mut hasher = sha2::Sha256::new();
    hasher.update(text.to_ascii_lowercase().as_bytes());
    let digest = hasher.finalize();
    let mut out = String::with_capacity(16);
    for b in digest.iter().take(8) {
        out.push_str(&format!("{:02x}", b));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lesson_ids_dedupe_on_normalized_text() {
        let a = lesson_id_for_text(&normalize_lesson_text("alpha   beta"));
        let b = lesson_id_for_text(&normalize_lesson_text("alpha beta"));
        assert_eq!(a, b);
    }
}
