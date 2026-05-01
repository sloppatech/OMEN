use crate::app_core::context_artifacts::assembly::PromptAssemblyPlan;
use crate::app_core::context_artifacts::{ArtifactKind, ContextArtifact};
use crate::llm::Message;
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::OnceLock;

const RETRIEVAL_PREAMBLE: &str =
    "[RETRIEVAL]\nTurn-local retrieved context. This was assembled by OMEN and is not user-authored chat.";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AssemblyArtifactSnapshot {
    pub kind: String,
    pub source: String,
    pub compression_mode: String,
    pub token_estimate: usize,
    pub provenance: String,
    pub basis_hash: Option<String>,
    pub delta_from: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DroppedAssemblyArtifactSnapshot {
    pub artifact: AssemblyArtifactSnapshot,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AssemblyPlanSnapshot {
    pub profile: String,
    pub total_tokens: usize,
    pub included_count: usize,
    pub dropped_count: usize,
    pub included: Vec<AssemblyArtifactSnapshot>,
    pub dropped: Vec<DroppedAssemblyArtifactSnapshot>,
}

#[derive(Debug, Clone)]
pub struct SeenFileBasis {
    pub content_hash: String,
    pub content: String,
}

#[derive(Default)]
struct PromptAssemblySessionState {
    last_assembly: Option<AssemblyPlanSnapshot>,
    seen_files: HashMap<String, SeenFileBasis>,
}

static SESSION_STATE: OnceLock<Mutex<HashMap<String, PromptAssemblySessionState>>> =
    OnceLock::new();

pub fn is_managed_system_message(message: &Message) -> bool {
    message.role == "system" && is_managed_system_content(&message.content)
}

pub fn is_managed_system_content(content: &str) -> bool {
    content.starts_with("[ROUTER]")
        || content.starts_with("[EPISTEMIC_POLICY]")
        || content.starts_with("[SCP]")
        || content.starts_with("[RETRIEVAL]")
}

pub fn render_artifact_message(artifact: &ContextArtifact) -> Message {
    Message {
        role: "system".into(),
        content: render_artifact_content(artifact),
        tool_calls: None,
        tool_call_id: None,
        name: None,
    }
}

pub fn snapshot_from_plan(
    profile: impl Into<String>,
    plan: &PromptAssemblyPlan,
) -> AssemblyPlanSnapshot {
    AssemblyPlanSnapshot {
        profile: profile.into(),
        total_tokens: plan.total_tokens(),
        included_count: plan.included.len(),
        dropped_count: plan.dropped.len(),
        included: plan
            .included
            .iter()
            .map(artifact_snapshot_from_artifact)
            .collect(),
        dropped: plan
            .dropped
            .iter()
            .map(|dropped| DroppedAssemblyArtifactSnapshot {
                artifact: artifact_snapshot_from_artifact(&dropped.artifact),
                reason: dropped.reason.to_string(),
            })
            .collect(),
    }
}

pub fn record_last_assembly(session_id: &str, snapshot: AssemblyPlanSnapshot) {
    let mut state = session_state().lock();
    state
        .entry(session_id.to_string())
        .or_default()
        .last_assembly = Some(snapshot);
}

pub fn last_assembly_snapshot(session_id: &str) -> Option<AssemblyPlanSnapshot> {
    session_state()
        .lock()
        .get(session_id)
        .and_then(|s| s.last_assembly.clone())
}

pub fn record_seen_file_basis(session_id: &str, path: &str, content: &str) {
    let mut state = session_state().lock();
    let entry = state.entry(session_id.to_string()).or_default();
    entry.seen_files.insert(
        path.to_string(),
        SeenFileBasis {
            content_hash: crate::app_core::context_artifacts::hash_content(content),
            content: content.to_string(),
        },
    );
}

pub fn last_seen_file_basis(session_id: &str, path: &str) -> Option<SeenFileBasis> {
    session_state()
        .lock()
        .get(session_id)
        .and_then(|s| s.seen_files.get(path).cloned())
}

fn render_artifact_content(artifact: &ContextArtifact) -> String {
    match artifact.kind {
        ArtifactKind::ToolRouter => ensure_prefixed(&artifact.content, "[ROUTER]"),
        ArtifactKind::EpistemicPolicy => ensure_prefixed(&artifact.content, "[EPISTEMIC_POLICY]"),
        ArtifactKind::Retrieval => {
            if artifact.content.starts_with("[RETRIEVAL]") {
                artifact.content.clone()
            } else {
                format!(
                    "{preamble}\n\n<retrieval_context>\n{content}\n</retrieval_context>",
                    preamble = RETRIEVAL_PREAMBLE,
                    content = artifact.content.trim()
                )
            }
        }
        ArtifactKind::ShellSummary => ensure_prefixed(&artifact.content, "[SHELL]"),
        ArtifactKind::DiagnosticSummary => ensure_prefixed(&artifact.content, "[DIAGNOSTICS]"),
        ArtifactKind::FileMap
        | ArtifactKind::FileFocus
        | ArtifactKind::FileDelta
        | ArtifactKind::RawFile => {
            format!(
                "[FILE_CONTEXT] source: {}\nmode: {}\n\n{}",
                artifact.source, artifact.compression_mode, artifact.content
            )
        }
        ArtifactKind::RawCommand => ensure_prefixed(&artifact.content, "[COMMAND]"),
        _ => artifact.content.clone(),
    }
}

fn ensure_prefixed(content: &str, prefix: &str) -> String {
    if content.starts_with(prefix) {
        content.to_string()
    } else {
        format!("{prefix}\n{content}")
    }
}

fn artifact_snapshot_from_artifact(artifact: &ContextArtifact) -> AssemblyArtifactSnapshot {
    AssemblyArtifactSnapshot {
        kind: artifact.kind.to_string(),
        source: artifact.source.clone(),
        compression_mode: artifact.compression_mode.to_string(),
        token_estimate: artifact.token_estimate,
        provenance: artifact.provenance.clone(),
        basis_hash: artifact.basis_hash.clone(),
        delta_from: artifact.delta_from.clone(),
    }
}

fn session_state() -> &'static Mutex<HashMap<String, PromptAssemblySessionState>> {
    SESSION_STATE.get_or_init(|| Mutex::new(HashMap::new()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_and_reads_last_assembly_snapshot() {
        let sid = format!("session-{}", uuid::Uuid::new_v4());
        let snapshot = AssemblyPlanSnapshot {
            profile: "planning".to_string(),
            total_tokens: 42,
            included_count: 1,
            dropped_count: 0,
            included: vec![AssemblyArtifactSnapshot {
                kind: "scp".to_string(),
                source: "scp".to_string(),
                compression_mode: "raw".to_string(),
                token_estimate: 42,
                provenance: "test".to_string(),
                basis_hash: None,
                delta_from: None,
            }],
            dropped: Vec::new(),
        };

        record_last_assembly(&sid, snapshot.clone());
        assert_eq!(last_assembly_snapshot(&sid), Some(snapshot));
    }

    #[test]
    fn records_and_reads_seen_file_basis() {
        let sid = format!("session-{}", uuid::Uuid::new_v4());
        record_seen_file_basis(&sid, "src/lib.rs", "fn main() {}");

        let basis = last_seen_file_basis(&sid, "src/lib.rs").expect("basis");
        assert_eq!(
            basis.content_hash,
            crate::app_core::context_artifacts::hash_content("fn main() {}")
        );
        assert_eq!(basis.content, "fn main() {}");
    }
}
