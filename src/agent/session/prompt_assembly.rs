use super::Session;
use crate::app_core::context_artifacts::assembly::{ContextAssembler, PromptAssemblyPlan};
use crate::app_core::context_artifacts::seen_set::SeenSet;
use crate::app_core::context_artifacts::{
    ArtifactKind, ArtifactPriority, CompressionMode, ContextArtifact,
};
use crate::app_core::prompt_assembly as app_prompt_assembly;
use crate::config::{ContextAssemblyProfileConfig, ContextAssemblyProfileKind};
use crate::llm::Message;
use anyhow::Result;
use std::collections::HashSet;
use std::sync::atomic::Ordering;

impl Session {
    /// Builds the messages to send to the LLM, including tool descriptions, MCP tool catalog,
    /// paged context + optional conversation summary, and artifact-backed hidden prompt packing.
    pub async fn messages_for_llm(&mut self) -> Result<Vec<Message>> {
        if let Some(sys_msg) = self.history.iter_mut().find(|m| m.role == "system") {
            if !self.tool_descriptions_injected {
                sys_msg.content.push_str("\n\n## Available Tools\n");
                sys_msg.content.push_str(&self.tools.cached_descriptions);
                sys_msg.content.push_str("\n\nTo use a tool, you MUST use the structured tool_calls field in your response delta. Do not output tool calls as plain text.");
                self.tool_descriptions_injected = true;
            }

            let mcp_ver = self.tools.current_mcp_version();
            if mcp_ver != self.injected_mcp_version {
                let desc = self.tools.mcp_descriptions();
                if !desc.is_empty() {
                    sys_msg.content.push_str(
                        "\n\n## MCP Tools (CALLABLE — use these for specialized tasks)\n",
                    );
                    sys_msg.content.push_str(&desc);
                    sys_msg.content.push_str(
                        "\n\nThese MCP tools are fully available to you via the tool_calls API. \
                        YOU MUST use them for tasks like binary analysis, decompilation, or reverse engineering \
                        instead of falling back to ls or execute_command. \
                        Call them exactly as you would any other tool.",
                    );
                }
                self.injected_mcp_version = mcp_ver;
            }

            crate::agent::cognition_base::inject_if_missing(sys_msg, self.tools.as_ref());
            crate::agent::epistemic_base::inject_if_missing(sys_msg, &self.epistemic_policy_config);

            let wants_reasoning = self.client.get_config().reasoning_mode;
            if wants_reasoning && !self.reasoning_hint_injected {
                sys_msg.content.push_str("\n\nREASONING MODE ENABLED: Provide detailed chain-of-thought before calling tools or answering.");
                self.reasoning_hint_injected = true;
            } else if !wants_reasoning && self.reasoning_hint_injected {
                if let Some(pos) = sys_msg.content.find("\n\nREASONING MODE ENABLED") {
                    sys_msg.content.truncate(pos);
                }
                self.reasoning_hint_injected = false;
            }
        }

        let (profile_kind, profile_cfg) = self.select_assembly_profile();
        let paged_messages = self.build_paged_messages().await?;
        let Some(base_system) = paged_messages.first().cloned() else {
            return Ok(Vec::new());
        };

        let conversation_window: Vec<Message> = paged_messages.into_iter().skip(1).collect();
        let assembly_plan = self.assemble_prompt_artifacts(profile_kind, &profile_cfg);
        let assembly_snapshot =
            app_prompt_assembly::snapshot_from_plan(profile_kind.as_str(), &assembly_plan);
        self.last_assembly_snapshot = Some(assembly_snapshot);

        self.seen_artifact_count_arc
            .store(self.seen_set.len(), Ordering::Relaxed);

        let mut messages_for_llm = vec![base_system];
        messages_for_llm.extend(
            assembly_plan
                .included
                .iter()
                .map(app_prompt_assembly::render_artifact_message),
        );
        messages_for_llm.extend(conversation_window);
        inject_visible_role_labels(&mut messages_for_llm);

        let total_tokens = messages_for_llm
            .iter()
            .map(Self::estimate_message_tokens)
            .sum();
        self.context_tokens_used
            .store(total_tokens, Ordering::Relaxed);

        Ok(messages_for_llm)
    }

    /// Produce a `PromptAssemblyPlan` from the currently active artifacts.
    /// Used for debug/audit — does not mutate seen_set.
    pub fn artifact_assembly_plan(&self, token_budget: usize) -> PromptAssemblyPlan {
        let (profile_kind, profile_cfg) = self.select_assembly_profile();
        let mut scratch_seen = SeenSet::new(self.seen_set.len() + self.active_artifacts.len());
        let forced_raw_kinds = forced_raw_kind_set(&profile_cfg);
        let dedup_enabled =
            self.context_assembly_config.enabled && self.context_assembly_config.dedup_enabled;
        let assembler = ContextAssembler::new(token_budget)
            .with_dedup(dedup_enabled)
            .with_forced_raw_kinds(forced_raw_kinds);
        assembler.assemble(
            self.prompt_artifact_candidates(profile_kind, &profile_cfg),
            &mut scratch_seen,
        )
    }

    pub fn seen_artifact_count(&self) -> usize {
        self.seen_set.len()
    }

    pub fn record_seen_file(&mut self, path: &str, content: &str) {
        let hash = crate::app_core::context_artifacts::hash_content(content);
        self.seen_set
            .record(path, &CompressionMode::Raw, None, &hash);
        self.seen_artifact_count_arc
            .store(self.seen_set.len(), Ordering::Relaxed);
    }

    pub fn last_seen_hash_for(&self, path: &str) -> Option<&str> {
        self.seen_set.last_content_hash_for(path)
    }

    pub fn register_turn_artifact(&mut self, artifact: ContextArtifact) {
        self.active_artifacts.push(artifact);
    }

    pub fn clear_turn_local_artifacts(&mut self) {
        self.active_artifacts.retain(|artifact| {
            !matches!(
                artifact.kind,
                ArtifactKind::ShellSummary
                    | ArtifactKind::DiagnosticSummary
                    | ArtifactKind::FileMap
                    | ArtifactKind::FileFocus
                    | ArtifactKind::FileDelta
                    | ArtifactKind::RawFile
                    | ArtifactKind::RawCommand
            )
        });
    }

    pub fn last_assembly_snapshot(&self) -> Option<app_prompt_assembly::AssemblyPlanSnapshot> {
        self.last_assembly_snapshot.clone()
    }

    fn prompt_artifact_candidates(
        &self,
        profile_kind: ContextAssemblyProfileKind,
        profile_cfg: &ContextAssemblyProfileConfig,
    ) -> Vec<ContextArtifact> {
        let mut candidates = Vec::new();

        candidates.extend(
            self.active_artifacts
                .iter()
                .filter(|a| a.kind == ArtifactKind::ToolRouter)
                .cloned(),
        );

        let plan_guard = self.active_plan.lock();
        if let Some(plan) = plan_guard.as_ref() {
            candidates.push(
                ContextArtifact::new(
                    ArtifactKind::ActivePlan,
                    "active_plan",
                    plan.format_for_system_prompt(),
                    CompressionMode::Raw,
                    ArtifactPriority::Critical,
                )
                .with_provenance("messages_for_llm"),
            );
        }

        candidates.extend(
            self.active_artifacts
                .iter()
                .filter(|a| a.kind != ArtifactKind::ToolRouter)
                .cloned()
                .map(|artifact| apply_profile_to_artifact(artifact, profile_kind, profile_cfg)),
        );

        candidates
    }

    fn select_assembly_profile(
        &self,
    ) -> (ContextAssemblyProfileKind, ContextAssemblyProfileConfig) {
        let query = self.last_user_query().unwrap_or_default();
        let lower = query.to_ascii_lowercase();
        let recent_error = self
            .history
            .iter()
            .rev()
            .filter(|message| message.role != "system")
            .take(12)
            .any(|message| contains_any_ascii(&message.content.to_ascii_lowercase(), ERROR_HINTS));

        let kind = if contains_any_ascii(&lower, REPLAY_HINTS) {
            ContextAssemblyProfileKind::EvalOrReplay
        } else if contains_any_ascii(&lower, DOCS_HINTS)
            || self
                .tool_router_prompt
                .as_deref()
                .map(|prompt| {
                    prompt.contains("docs_search")
                        || prompt.contains("docs_semantic_search")
                        || prompt.contains("document_codebase")
                })
                .unwrap_or(false)
        {
            ContextAssemblyProfileKind::DocsOrSummary
        } else if contains_any_ascii(&lower, DEBUG_HINTS) || recent_error {
            ContextAssemblyProfileKind::Debugging
        } else if contains_any_ascii(&lower, PATCH_HINTS) {
            ContextAssemblyProfileKind::PatchGeneration
        } else {
            ContextAssemblyProfileKind::Planning
        };

        (
            kind,
            self.context_assembly_config.profiles.for_kind(kind).clone(),
        )
    }

    fn assemble_prompt_artifacts(
        &mut self,
        profile_kind: ContextAssemblyProfileKind,
        profile_cfg: &ContextAssemblyProfileConfig,
    ) -> PromptAssemblyPlan {
        let max_tokens = if self.context_assembly_config.enabled {
            self.context_assembly_config.max_assembly_tokens
        } else {
            usize::MAX / 4
        };
        let token_budget = max_tokens.saturating_mul(profile_cfg.budget_pct.clamp(1, 100)) / 100;
        let dedup_enabled =
            self.context_assembly_config.enabled && self.context_assembly_config.dedup_enabled;
        let forced_raw_kinds = forced_raw_kind_set(profile_cfg);
        let assembler = ContextAssembler::new(token_budget.max(1))
            .with_dedup(dedup_enabled)
            .with_forced_raw_kinds(forced_raw_kinds);
        assembler.assemble(
            self.prompt_artifact_candidates(profile_kind, profile_cfg),
            &mut self.seen_set,
        )
    }
}

fn inject_visible_role_labels(messages: &mut [Message]) {
    for message in messages {
        let prefix = match message.role.as_str() {
            "user" => "USER:",
            "assistant" => "OMEN:",
            _ => continue,
        };

        if !message.content.starts_with(prefix) {
            message.content = format!("{} {}", prefix, message.content);
        }
    }
}

const DOCS_HINTS: &[&str] = &[
    "docs",
    "documentation",
    "summarize",
    "summary",
    "rustdoc",
    "lazarus",
    "fpc",
];
const DEBUG_HINTS: &[&str] = &[
    "debug", "failing", "failure", "panic", "trace", "stack", "compile", "error", "broken",
];
const PATCH_HINTS: &[&str] = &[
    "fix",
    "edit",
    "patch",
    "implement",
    "change",
    "refactor",
    "regression",
];
const REPLAY_HINTS: &[&str] = &[
    "audit",
    "replay",
    "context explain",
    "context_explain",
    "assembly",
    "why was context",
];
const ERROR_HINTS: &[&str] = &[
    "error:",
    "failed",
    "panic",
    "no such file",
    "permission denied",
];

fn apply_profile_to_artifact(
    mut artifact: ContextArtifact,
    profile_kind: ContextAssemblyProfileKind,
    profile_cfg: &ContextAssemblyProfileConfig,
) -> ContextArtifact {
    let kind_label = artifact.kind.to_string();
    if profile_cfg
        .boost_kinds
        .iter()
        .any(|boost| boost == &kind_label)
    {
        artifact.priority = match artifact.priority {
            ArtifactPriority::Critical => ArtifactPriority::Critical,
            ArtifactPriority::High => ArtifactPriority::High,
            ArtifactPriority::Medium => ArtifactPriority::High,
            ArtifactPriority::Low => ArtifactPriority::Medium,
        };
    }

    if !profile_cfg.prefer_compressed
        && matches!(
            profile_kind,
            ContextAssemblyProfileKind::PatchGeneration | ContextAssemblyProfileKind::EvalOrReplay
        )
        && matches!(
            artifact.kind,
            ArtifactKind::ShellSummary | ArtifactKind::DiagnosticSummary
        )
    {
        artifact.priority = ArtifactPriority::Low;
    }

    artifact
}

fn forced_raw_kind_set(profile_cfg: &ContextAssemblyProfileConfig) -> HashSet<ArtifactKind> {
    profile_cfg
        .force_raw_kinds
        .iter()
        .filter_map(|label| artifact_kind_from_label(label))
        .collect()
}

fn artifact_kind_from_label(label: &str) -> Option<ArtifactKind> {
    match label {
        "tool_router" => Some(ArtifactKind::ToolRouter),
        "epistemic_policy" => Some(ArtifactKind::EpistemicPolicy),
        "active_plan" => Some(ArtifactKind::ActivePlan),
        "scp" => Some(ArtifactKind::Scp),
        "repo_map" => Some(ArtifactKind::RepoMap),
        "repo_map_focus" => Some(ArtifactKind::RepoMapFocus),
        "docs" => Some(ArtifactKind::Docs),
        "memory" => Some(ArtifactKind::Memory),
        "retrieval" => Some(ArtifactKind::Retrieval),
        "file_map" => Some(ArtifactKind::FileMap),
        "file_focus" => Some(ArtifactKind::FileFocus),
        "file_delta" => Some(ArtifactKind::FileDelta),
        "shell_summary" => Some(ArtifactKind::ShellSummary),
        "diagnostic_summary" => Some(ArtifactKind::DiagnosticSummary),
        "raw_file" => Some(ArtifactKind::RawFile),
        "raw_command" => Some(ArtifactKind::RawCommand),
        _ => None,
    }
}

fn contains_any_ascii(haystack: &str, needles: &[&str]) -> bool {
    needles.iter().any(|needle| haystack.contains(needle))
}
