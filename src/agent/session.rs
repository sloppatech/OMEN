use crate::agent::epistemic_classifier::EpistemicSessionState;
use crate::agent::plan::SharedPlan;
use crate::agent::tools::{ToolCall, ToolRegistry};
use crate::app_core::context_artifacts::seen_set::SeenSet;
use crate::app_core::context_artifacts::{
    ArtifactKind, ArtifactPriority, CompressionMode, ContextArtifact,
};
use crate::app_core::epistemic_policy::PolicyOutcome;
use crate::app_core::prompt_assembly::AssemblyPlanSnapshot;
use crate::config::ContextAssemblyConfig;
use crate::llm::openai_compat::{ApiToolCall, OpenAiCompatClient};
#[allow(dead_code)]
use crate::llm::Message;
use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, HashSet, VecDeque};
use std::hash::{Hash, Hasher};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

pub struct Session {
    pub history: Vec<Message>,
    pub client: OpenAiCompatClient,
    pub tools: Arc<ToolRegistry>,
    pub abort_handle: Option<tokio::task::AbortHandle>,
    /// Shared with ContextStatusTool so the model can read accurate token counts.
    pub context_tokens_used: Arc<AtomicUsize>,
    /// Shared with ContextStatusTool for seen-artifact count display (ADR 0018 §8).
    pub seen_artifact_count_arc: Arc<AtomicUsize>,
    context_summary: String,
    summary_dirty: bool,
    files_read_since_compaction: Vec<String>,
    files_modified_since_compaction: Vec<String>,
    pub active_plan: SharedPlan,
    tool_descriptions_injected: bool,
    injected_mcp_version: usize,
    reasoning_hint_injected: bool,
    max_steps: usize,
    current_step: usize,
    force_text_only: bool,
    recent_tool_calls: VecDeque<(String, u64, usize)>,
    consecutive_errors: HashMap<String, usize>,
    tool_history: VecDeque<(String, u64)>,
    tool_schema_allowlist: Option<HashSet<String>>,
    tool_router_prompt: Option<String>,
    context_assembly_config: ContextAssemblyConfig,
    epistemic_policy_config: crate::config::EpistemicPolicyConfig,
    epistemic_session_state: EpistemicSessionState,
    epistemic_turn_outcome: Option<PolicyOutcome>,
    /// Session-scoped seen-content index for dedup and delta-aware rereads (ADR 0018).
    seen_set: SeenSet,
    /// Currently active system-prompt artifacts tracked for assembly audit.
    active_artifacts: Vec<ContextArtifact>,
    last_assembly_snapshot: Option<AssemblyPlanSnapshot>,
}

impl Session {
    pub fn new(
        client: OpenAiCompatClient,
        system_prompt: String,
        tools: Arc<ToolRegistry>,
        active_plan: SharedPlan,
        max_steps: usize,
        context_tokens_used: Arc<AtomicUsize>,
        seen_artifact_count_arc: Arc<AtomicUsize>,
    ) -> Self {
        let system_msg = Message {
            role: "system".into(),
            content: system_prompt,
            tool_calls: None,
            tool_call_id: None,
            name: None,
        };

        Self {
            history: vec![system_msg],
            client,
            tools,
            abort_handle: None,
            context_tokens_used,
            seen_artifact_count_arc,
            context_summary: String::new(),
            summary_dirty: false,
            files_read_since_compaction: Vec::new(),
            files_modified_since_compaction: Vec::new(),
            active_plan,
            tool_descriptions_injected: false,
            injected_mcp_version: usize::MAX,
            reasoning_hint_injected: false,
            max_steps,
            current_step: 0,
            force_text_only: false,
            recent_tool_calls: VecDeque::new(),
            consecutive_errors: HashMap::new(),
            tool_history: VecDeque::new(),
            tool_schema_allowlist: None,
            tool_router_prompt: None,
            context_assembly_config: ContextAssemblyConfig::default(),
            epistemic_policy_config: crate::config::EpistemicPolicyConfig::default(),
            epistemic_session_state: EpistemicSessionState::default(),
            epistemic_turn_outcome: None,
            seen_set: SeenSet::new(200),
            active_artifacts: Vec::new(),
            last_assembly_snapshot: None,
        }
    }

    /// Share MCP tool registration state with an existing ToolRegistry.
    /// Must be called before `self.tools` is cloned anywhere else.
    pub fn adopt_mcp_from(&mut self, source: &Arc<ToolRegistry>) {
        if let Some(reg) = Arc::get_mut(&mut self.tools) {
            reg.mcp = source.mcp.clone();
        }
    }

    /// Returns `(tokens_used, context_max, safety_margin)` based on the last generation.
    pub fn context_usage(&self) -> (usize, usize, usize) {
        let used = self.context_tokens_used.load(Ordering::Relaxed);
        let cfg = self.client.get_config();
        let max = cfg.context_length;
        let margin = cfg.context_safety_margin;
        (used, max, margin)
    }

    pub fn set_epistemic_policy_config(&mut self, config: crate::config::EpistemicPolicyConfig) {
        self.epistemic_policy_config = config;
    }

    pub fn set_context_assembly_config(&mut self, config: ContextAssemblyConfig) {
        self.context_assembly_config = config.clone();
        self.seen_set = SeenSet::new(config.max_seen_artifacts);
        self.seen_artifact_count_arc.store(0, Ordering::Relaxed);
    }

    pub fn cancel_generation(&mut self) {
        if let Some(handle) = self.abort_handle.take() {
            handle.abort();
        }
    }

    pub fn set_structured_context_prompt(&mut self, prompt: Option<String>) {
        // Remove any previous structured context injection messages.
        self.history
            .retain(|m| !(m.role == "system" && m.content.starts_with("[SCP]")));

        let Some(content) = prompt else {
            self.active_artifacts
                .retain(|a| a.kind != ArtifactKind::Scp);
            return;
        };

        // Dedup: if the content hash matches the last SCP we sent, skip re-injection.
        let artifact = ContextArtifact::new(
            ArtifactKind::Scp,
            "scp",
            &content,
            CompressionMode::Raw,
            ArtifactPriority::High,
        )
        .with_provenance("set_structured_context_prompt");

        // Update active artifact record regardless of dedup (content may have changed).
        self.active_artifacts
            .retain(|a| a.kind != ArtifactKind::Scp);
        self.active_artifacts.push(artifact);
        let msg = Message {
            role: "system".into(),
            content,
            tool_calls: None,
            tool_call_id: None,
            name: None,
        };

        // Insert right after the main system prompt (index 0), but keep the Tool Router
        // guidance (if present) ahead of SCP so the model sees tool constraints first.
        if self.history.is_empty() {
            self.history.push(msg);
        } else if self.history.len() == 1 {
            self.history.push(msg);
        } else {
            let insert_at = self
                .history
                .iter()
                .enumerate()
                .skip(1)
                .take_while(|(_, m)| {
                    m.role == "system"
                        && (m.content.starts_with("[ROUTER]")
                            || m.content.starts_with("[EPISTEMIC_POLICY]")
                            || m.content.starts_with("[SCP]"))
                })
                .map(|(i, _)| i + 1)
                .last()
                .unwrap_or(1)
                .min(self.history.len());
            self.history.insert(insert_at, msg);
        }
        self.cap_history();
    }

    pub fn set_retrieval_context_prompt(&mut self, context: Option<String>) {
        self.history
            .retain(|m| !(m.role == "system" && m.content.starts_with("[RETRIEVAL]")));

        let Some(context) = context
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
        else {
            self.active_artifacts
                .retain(|a| a.kind != ArtifactKind::Retrieval);
            return;
        };

        let rendered = format!(
            "[RETRIEVAL]\n\
            SYSTEM NOTICE — READ-ONLY ARCHIVE. The following items are semantic search results \
            from past sessions, included for background reference only. They are NOT part of the \
            current conversation. Do NOT greet the user, re-introduce yourself, or treat these \
            as new messages. Continue the active conversation without acknowledgement of this block.\n\n\
            <retrieval_context>\n{}\n</retrieval_context>",
            context
        );

        let artifact = ContextArtifact::new(
            ArtifactKind::Retrieval,
            "retrieval",
            &rendered,
            CompressionMode::Raw,
            ArtifactPriority::High,
        )
        .with_provenance("set_retrieval_context_prompt");

        self.active_artifacts
            .retain(|a| a.kind != ArtifactKind::Retrieval);
        self.active_artifacts.push(artifact);

        let msg = Message {
            role: "system".into(),
            content: rendered,
            tool_calls: None,
            tool_call_id: None,
            name: None,
        };

        if self.history.is_empty() {
            self.history.push(msg);
        } else if self.history.len() == 1 {
            self.history.push(msg);
        } else {
            let insert_at = self
                .history
                .iter()
                .enumerate()
                .skip(1)
                .take_while(|(_, m)| {
                    m.role == "system"
                        && (m.content.starts_with("[ROUTER]")
                            || m.content.starts_with("[EPISTEMIC_POLICY]")
                            || m.content.starts_with("[SCP]")
                            || m.content.starts_with("[RETRIEVAL]"))
                })
                .map(|(i, _)| i + 1)
                .last()
                .unwrap_or(1)
                .min(self.history.len());
            self.history.insert(insert_at, msg);
        }
        self.cap_history();
    }

    pub fn set_tool_router_prompt(&mut self, prompt: Option<String>) {
        // Remove any previous router injection messages.
        self.history
            .retain(|m| !(m.role == "system" && m.content.starts_with("[ROUTER]")));

        self.active_artifacts
            .retain(|a| a.kind != ArtifactKind::ToolRouter);
        self.tool_router_prompt = prompt.clone();
        let Some(content) = prompt else { return };
        self.active_artifacts.push(
            ContextArtifact::new(
                ArtifactKind::ToolRouter,
                "tool_router",
                &content,
                CompressionMode::Raw,
                ArtifactPriority::Critical,
            )
            .with_provenance("set_tool_router_prompt"),
        );
        let msg = Message {
            role: "system".into(),
            content,
            tool_calls: None,
            tool_call_id: None,
            name: None,
        };

        // Insert right after the main system prompt (index 0).
        if self.history.is_empty() {
            self.history.push(msg);
        } else if self.history.len() == 1 {
            self.history.push(msg);
        } else {
            self.history.insert(1, msg);
        }
        self.cap_history();
    }

    pub fn abort_generation(&mut self) {
        self.cancel_generation();
    }

    pub fn begin_user_turn(&mut self, input: String) -> Message {
        // Reset loop mitigation state for each new user turn
        self.current_step = 0;
        self.force_text_only = false;
        self.recent_tool_calls.clear();
        self.consecutive_errors.clear();
        self.tool_history.clear();
        // Reset read tracker for dedup/loop prevention (staleness detection persists)
        self.tools.read_tracker.lock().reset_turn();
        self.clear_turn_local_artifacts();
        self.set_epistemic_turn_policy(None);

        let user_msg = Message {
            role: "user".into(),
            content: input,
            tool_calls: None,
            tool_call_id: None,
            name: None,
        };
        self.history.push(user_msg.clone());
        self.cap_history();
        user_msg
    }

    pub fn begin_continue_turn(&mut self) -> Message {
        self.clear_turn_local_artifacts();
        let continue_msg = Message {
            role: "user".into(),
            content:
                "Continue exactly where you left off. Do not repeat what you have already written."
                    .into(),
            tool_calls: None,
            tool_call_id: None,
            name: None,
        };
        self.history.push(continue_msg.clone());
        self.cap_history();
        continue_msg
    }

    /// Records the assistant tool-call message and the tool output message in history, then
    /// updates loop mitigation state. Returns the two persisted messages (assistant tool-call + tool).
    pub fn record_tool_result_exchange(
        &mut self,
        result: String,
        tool_call: &ToolCall,
    ) -> Vec<Message> {
        let api_tool_call = ApiToolCall {
            id: tool_call.id.clone(),
            r#type: "function".to_string(),
            function: crate::llm::openai_compat::ApiFunction {
                name: tool_call.name.clone(),
                arguments: serde_json::to_string(&tool_call.arguments)
                    .unwrap_or_else(|_| "{}".to_string()),
            },
        };

        let assistant_msg = Message {
            role: "assistant".into(),
            content: String::new(),
            tool_calls: Some(vec![api_tool_call.clone()]),
            tool_call_id: None,
            name: None,
        };

        let tool_content = format!("<tool_output>\n{}\n</tool_output>", result);

        let tool_msg = Message {
            role: "tool".into(),
            content: tool_content,
            tool_calls: None,
            tool_call_id: Some(tool_call.id.clone()),
            name: Some(tool_call.name.clone()),
        };

        self.history.push(assistant_msg.clone());
        self.history.push(tool_msg.clone());
        self.cap_history();

        self.apply_tool_result_guards(tool_call, &result);
        vec![assistant_msg, tool_msg]
    }

    /// Record multiple tool results as a *single* assistant tool-call message followed by
    /// multiple tool output messages. This matches the LLM tool-calls API contract for
    /// batched tool calls.
    pub fn record_tool_results_batch(
        &mut self,
        exchanges: Vec<(ToolCall, String)>,
    ) -> Vec<Message> {
        if exchanges.is_empty() {
            return Vec::new();
        }

        let api_tool_calls: Vec<ApiToolCall> = exchanges
            .iter()
            .map(|(tool_call, _)| ApiToolCall {
                id: tool_call.id.clone(),
                r#type: "function".to_string(),
                function: crate::llm::openai_compat::ApiFunction {
                    name: tool_call.name.clone(),
                    arguments: serde_json::to_string(&tool_call.arguments)
                        .unwrap_or_else(|_| "{}".to_string()),
                },
            })
            .collect();

        let assistant_msg = Message {
            role: "assistant".into(),
            content: String::new(),
            tool_calls: Some(api_tool_calls),
            tool_call_id: None,
            name: None,
        };

        let mut added: Vec<Message> = Vec::new();
        self.history.push(assistant_msg.clone());
        added.push(assistant_msg);

        for (tool_call, result) in exchanges {
            let tool_content = format!("<tool_output>\n{}\n</tool_output>", result);
            let tool_msg = Message {
                role: "tool".into(),
                content: tool_content,
                tool_calls: None,
                tool_call_id: Some(tool_call.id.clone()),
                name: Some(tool_call.name.clone()),
            };
            self.history.push(tool_msg.clone());
            added.push(tool_msg);
            self.apply_tool_result_guards(&tool_call, &result);
        }
        self.cap_history();
        added
    }

    fn apply_tool_result_guards(&mut self, tool_call: &ToolCall, result: &str) {
        // ── Loop Mitigation Guards ────────────────────────────────────────────
        let tool_name = tool_call.name.clone();
        let args_hash = Self::hash_args(&tool_name, &tool_call.arguments);

        // Guard 1: Doom loop detection (same tool+args 3× consecutive)
        let doom_triggered = {
            if let Some(front) = self.recent_tool_calls.front_mut() {
                if front.0 == tool_name && front.1 == args_hash {
                    front.2 += 1;
                    front.2 >= 3
                } else {
                    self.recent_tool_calls.clear();
                    self.recent_tool_calls
                        .push_front((tool_name.clone(), args_hash, 1));
                    false
                }
            } else {
                self.recent_tool_calls
                    .push_front((tool_name.clone(), args_hash, 1));
                false
            }
        };
        if doom_triggered {
            self.history.push(Message {
                role: "system".into(),
                content: format!(
                    "[LOOP GUARD] You called '{}' with identical arguments 3 times in a row. \
                    You MUST stop and explain to the user why you cannot proceed, or try a \
                    fundamentally different approach.",
                    tool_name
                ),
                tool_calls: None,
                tool_call_id: None,
                name: None,
            });
        }

        // Guard 2: Max steps counter
        self.current_step += 1;
        if self.current_step >= self.max_steps {
            self.force_text_only = true;
            self.history.push(Message {
                role: "system".into(),
                content: format!(
                    "[LOOP GUARD] You have taken {} tool calls (the maximum for this turn). \
                    Tool use is now DISABLED. Summarize your work and respond in plain text only.",
                    self.current_step
                ),
                tool_calls: None,
                tool_call_id: None,
                name: None,
            });
        }

        // Guard 3: Error loop prevention
        let is_error = result.starts_with("Error:") || result.starts_with("Unknown tool:");
        if is_error {
            let count = self
                .consecutive_errors
                .entry(tool_name.clone())
                .or_insert(0);
            *count += 1;
            if *count >= 3 {
                let content = match tool_name.as_str() {
                    "selfmod_apply" => format!(
                        "[LOOP GUARD] selfmod_apply has failed {} consecutive times. \
                        Do NOT retry with the same plan_id. \
                        Call selfmod_plan to create a fresh plan, then call selfmod_apply \
                        with the new plan_id.",
                        *count
                    ),
                    "selfmod_plan" => format!(
                        "[LOOP GUARD] selfmod_plan has failed {} consecutive times. \
                        Read the target file(s) first with read_file, fix the change spec, \
                        then retry selfmod_plan.",
                        *count
                    ),
                    _ => format!(
                        "[LOOP GUARD] Tool '{}' has failed {} consecutive times. \
                        Stop retrying and inform the user of the failure.",
                        tool_name, *count
                    ),
                };
                self.history.push(Message {
                    role: "system".into(),
                    content,
                    tool_calls: None,
                    tool_call_id: None,
                    name: None,
                });
            }
        } else {
            self.consecutive_errors.remove(&tool_name);
        }

        // Guard 4: Cycle detection (same tool+args 3× in last 20 calls)
        self.tool_history.push_back((tool_name.clone(), args_hash));
        if self.tool_history.len() > 20 {
            self.tool_history.pop_front();
        }
        let cycle_count = self
            .tool_history
            .iter()
            .filter(|(n, h)| *n == tool_name && *h == args_hash)
            .count();
        if cycle_count >= 3 && !doom_triggered {
            self.history.push(Message {
                role: "system".into(),
                content: format!(
                    "[LOOP GUARD] Cycle detected: '{}' with the same arguments appeared {} times \
                    in recent history. Consider a different approach or explain the obstacle to the user.",
                    tool_name, cycle_count
                ),
                tool_calls: None,
                tool_call_id: None,
                name: None,
            });
        }

        // Guard 5: Alternating Pattern Detection (A -> B -> A)
        if self.tool_history.len() >= 3 {
            let last_3: Vec<_> = self.tool_history.iter().rev().take(3).collect();
            // last_3[0] is current, [1] is previous, [2] is before that
            if last_3[0] == last_3[2] && last_3[0] != last_3[1] {
                self.history.push(Message {
                    role: "system".into(),
                    content: format!(
                        "[LOOP GUARD] Alternating pattern detected: '{}' -> '{}' -> '{}'. \
                        You appear to be stuck in a loop. Break the cycle by trying something else.",
                        last_3[2].0, last_3[1].0, last_3[0].0
                    ),
                    tool_calls: None,
                    tool_call_id: None,
                    name: None,
                });
            }
        }
        // ── End Loop Mitigation Guards ────────────────────────────────────────
    }

    pub fn inject_system_nudge(&mut self, content: String) {
        self.history.push(Message {
            role: "system".into(),
            content,
            tool_calls: None,
            tool_call_id: None,
            name: None,
        });
    }

    pub fn record_assistant_message(&mut self, content: String) -> Message {
        let msg = Message {
            role: "assistant".into(),
            content,
            tool_calls: None,
            tool_call_id: None,
            name: None,
        };
        self.history.push(msg.clone());
        self.cap_history();
        msg
    }

    pub fn tool_schemas_for_llm(&self) -> Vec<serde_json::Value> {
        if self.force_text_only {
            Vec::new()
        } else {
            let schemas = self.tools.get_schemas();
            let Some(allow) = self.tool_schema_allowlist.as_ref() else {
                return schemas;
            };
            schemas
                .into_iter()
                .filter(|schema| {
                    schema
                        .get("function")
                        .and_then(|f| f.get("name"))
                        .and_then(|n| n.as_str())
                        .map(|name| allow.contains(name))
                        .unwrap_or(true)
                })
                .collect()
        }
    }

    pub fn set_tool_schema_allowlist(&mut self, allow: Option<HashSet<String>>) {
        self.tool_schema_allowlist = allow;
    }

    pub fn last_user_query(&self) -> Option<String> {
        self.history
            .iter()
            .rev()
            .find(|m| m.role == "user")
            .map(|m| m.content.clone())
    }

    pub fn take_context_summary_if_dirty(&mut self) -> Option<String> {
        if self.summary_dirty && !self.context_summary.trim().is_empty() {
            self.summary_dirty = false;
            Some(self.context_summary.clone())
        } else {
            None
        }
    }

    fn hash_args(tool_name: &str, args: &serde_json::Value) -> u64 {
        let canonical = serde_json::to_string(args).unwrap_or_default();
        let mut hasher = DefaultHasher::new();
        tool_name.hash(&mut hasher);
        canonical.hash(&mut hasher);
        hasher.finish()
    }

    fn cap_history(&mut self) {
        // Cap history to 50 messages, keeping the system prompt at index 0.
        const MAX_HISTORY: usize = 50;
        if self.history.len() > MAX_HISTORY {
            let to_remove = self.history.len() - MAX_HISTORY;
            // Remove messages from index 1 (after system prompt)
            self.history.drain(1..=to_remove);
        }
    }
}

mod compaction;
mod epistemic;
mod prompt_assembly;

impl Session {
    pub fn set_context_summary(&mut self, summary: Option<String>) {
        self.context_summary = summary.unwrap_or_default();
        self.summary_dirty = false;
    }

    pub fn detect_completion_signals(content: &str) -> bool {
        let lower = content.to_lowercase();
        let phrases = [
            "task complete",
            "task is complete",
            "i'm done",
            "i am done",
            "finished",
            "successfully completed",
            "all done",
            "that's all",
            "that completes",
        ];

        for phrase in phrases {
            if lower.contains(phrase) {
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
#[path = "session_tests/mod.rs"]
mod tests;
