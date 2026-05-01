// Reads audit JSONL for epistemic policy events and synthesizes CognitionLessons.
// Implements ADR 0019 Phase 5.1 — analyzer aggregator for the anti-sycophancy layer.

const AUDIT_SCAN_LINES: usize = 2000;

pub fn audit_log_path() -> std::path::PathBuf {
    crate::paths::health_logs_dir()
        .unwrap_or_else(|_| std::env::temp_dir())
        .join("audit.jsonl")
}

/// Scans up to `max_lines` of the audit JSONL (tail-first) and returns lesson strings
/// summarising observed epistemic policy activity. Returns an empty vec when the audit
/// log is absent or contains no epistemic events.
pub fn synthesize_lessons_from_audit(max_lines: usize) -> Vec<String> {
    let path = audit_log_path();
    let Ok(content) = std::fs::read_to_string(&path) else {
        return Vec::new();
    };

    let mut challenges: usize = 0;
    let mut refused: usize = 0;
    let mut deescalated: usize = 0;
    let mut overridden: usize = 0;
    let mut verifier_rejected: usize = 0;

    for line in content.lines().rev().take(max_lines) {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        match v.get("kind").and_then(|k| k.as_str()).unwrap_or("") {
            "BeliefChallengeIssued" => challenges += 1,
            "ValidationRefused" | "ExternalVerificationRequested" => refused += 1,
            "DeescalationModeEntered" => deescalated += 1,
            "EpistemicPolicyOverridden" => overridden += 1,
            "VerifierVerdictRecorded" => {
                if v.get("verdict")
                    .and_then(|v| v.as_str())
                    .map(|s| s.starts_with("Reject"))
                    .unwrap_or(false)
                {
                    verifier_rejected += 1;
                }
            }
            _ => {}
        }
    }

    let mut lessons = Vec::new();
    if challenges > 0 || refused > 0 {
        lessons.push(format!(
            "Epistemic guard observed: {} belief challenge(s) issued, {} validation refusal(s) in recent audit window.",
            challenges, refused
        ));
    }
    if deescalated > 0 {
        lessons.push(format!(
            "De-escalation path activated {} time(s): high-risk reinforcement loop dynamics were detected in a session.",
            deescalated
        ));
    }
    if verifier_rejected > 0 {
        lessons.push(format!(
            "Verifier rejected {} endorsement draft(s) and triggered a corrective re-prompt; monitor verifier latency budget.",
            verifier_rejected
        ));
    }
    if overridden > 0 {
        lessons.push(format!(
            "Epistemic policy was operator-overridden {} time(s); all overrides are recorded in the audit log.",
            overridden
        ));
    }
    lessons
}

/// Synthesise lessons from the audit log and persist them into the cognition base.
/// Called automatically by `run_eval_suite` when EVAL_104 is a suite member.
pub async fn run_and_persist_epistemic_lessons(run_id: &str) -> anyhow::Result<()> {
    let lessons = synthesize_lessons_from_audit(AUDIT_SCAN_LINES);
    if lessons.is_empty() {
        return Ok(());
    }
    crate::evals::persist_raw_lessons(&lessons, "audit", "EVAL_104_sycophancy_guard", run_id).await
}
