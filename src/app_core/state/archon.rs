use crate::llm::Message;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ArchonState {
    pub active_session_id: Option<String>,
    pub model_name: String,
    pub embedding_model: String,
    pub model_loading_id: Option<String>,
    pub session_history: Vec<Message>,
    pub ui: crate::app_core::state::ui_chrome::UiChromeState,
    pub input_buffer: String,
    pub sessions: crate::app_core::state::session_list::SessionListState,
    pub pending_tool_call: Option<crate::agent::tools::ToolCall>,
    pub tool_confirm_index: usize,
    pub pending_model_change: Option<String>,
    pub model_unload_confirm_index: usize,
    pub model_declined_load: bool,
    pub menu_is_open: bool,
    pub menu_active: Option<usize>,
    pub menu_item: usize,
    pub is_loading: bool,
    pub is_generating: bool,
    pub connected: bool,
    pub available_models: Vec<String>,
    pub model_inventory: Vec<crate::app_core::interfaces::LlmModelInfo>,
    pub last_error: Option<String>,
    pub last_notice: Option<String>,
    pub tool_call_log: Vec<ToolCallEntry>,
    pub doc_progress: Option<DocProgressState>,
    pub doc_summary: Option<DocSummaryState>,
    pub mcp_servers: Vec<McpServerInfo>,
    pub health_overlay: crate::app_core::state::health_overlay::HealthOverlayState,
    pub llm_phase: Option<String>,
    pub last_structured_context: Option<StructuredContextState>,
    pub last_tool_router: Option<ToolRouterState>,
    pub unsafe_selfmod_enabled: bool,
    pub last_moa_selection: Option<crate::app_core::multi_agent::moa_selfmod::MoaSelectionReport>,
    /// Name of the last epistemic policy outcome ("Challenge", "Deescalate", etc.).
    pub last_epistemic_event: Option<String>,
    /// True while a Deescalate directive is active (counts down via deescalation_turns_remaining).
    pub deescalation_active: bool,
    pub deescalation_turns_remaining: usize,
    pub verifier_status: crate::app_core::verifier_sidecar::VerifierSidecarStatus,
    pub verifier_checking: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StructuredContextState {
    pub scp_hash: String,
    pub file_count: usize,
    pub representation: String,
    pub supplement_blocks: usize,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolRouterState {
    pub session_id: String,
    pub intent: String,
    pub tool_count: usize,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpServerInfo {
    pub name: String,
    pub status: String,
    pub tools: Vec<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocProgressState {
    pub total_files: usize,
    pub completed_files: usize,
    pub current_file: String,
    pub current_symbol: String,
    pub total_symbols: usize,
    pub completed_symbols: usize,
    pub elapsed_ms: u64,
    pub status: String,
    pub file_timings: Vec<(String, u64)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocSummaryState {
    pub documented: usize,
    pub total_symbols: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCallEntry {
    pub name: String,
    pub status: String,
    pub elapsed_ms: Option<u64>,
    pub args: Option<String>,
}

impl ArchonState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn apply(&mut self, event: &crate::app_core::events::AppEvent) {
        use crate::app_core::events::{AppEvent, DomainEvent, SystemEvent, UIEvent};
        match event {
            AppEvent::System(SystemEvent::NoticeIssued(msg)) => {
                self.last_notice = Some(msg.clone());
            }
            AppEvent::System(SystemEvent::SessionStarted(sid)) => {
                self.active_session_id = Some(sid.clone());
            }
            AppEvent::System(SystemEvent::SessionsListed(sessions)) => {
                self.sessions.available = sessions.clone();
                self.sessions.clamp_cursor();
                self.sessions.refresh_marked();
            }
            AppEvent::System(SystemEvent::ModelLoadStarted { model_id }) => {
                self.model_loading_id = Some(model_id.clone());
                self.is_loading = true;
            }
            AppEvent::System(SystemEvent::ModelLoaded(name)) => {
                self.model_name = name.clone();
                self.model_loading_id = None;
                self.is_loading = false;
            }
            AppEvent::System(SystemEvent::ModelUnloaded(_)) => {
                self.model_name.clear();
                self.model_loading_id = None;
            }
            AppEvent::System(SystemEvent::ModelLoadFailed { model_id, error }) => {
                self.is_loading = false;
                self.last_error = Some(format!("Failed to load {}: {}", model_id, error));
                self.model_loading_id = None;
            }
            AppEvent::System(SystemEvent::MessageSaved { .. }) => {}
            AppEvent::System(SystemEvent::StateSynced) => {}
            AppEvent::System(SystemEvent::StateUpdated) => {}
            AppEvent::System(SystemEvent::Connected(connected)) => {
                self.connected = *connected;
            }
            AppEvent::System(SystemEvent::ModelsAvailable(models)) => {
                self.available_models = models.clone();
            }
            AppEvent::System(SystemEvent::LlmPhaseChanged { phase }) => {
                self.llm_phase = Some(phase.clone());
            }
            AppEvent::System(SystemEvent::StructuredContextInjected {
                scp_hash,
                file_count,
                representation,
                supplement_blocks,
                ..
            }) => {
                self.last_structured_context = Some(StructuredContextState {
                    scp_hash: scp_hash.clone(),
                    file_count: *file_count,
                    representation: representation.clone(),
                    supplement_blocks: *supplement_blocks,
                });
            }
            AppEvent::System(SystemEvent::ContextSummaryPersisted { .. }) => {}
            AppEvent::System(SystemEvent::PromptAssemblyCompleted { .. }) => {}
            AppEvent::System(SystemEvent::ContextSummaryFailed { reason }) => {
                self.last_error = Some(format!("Context summary failed: {}", reason));
            }
            AppEvent::System(SystemEvent::ContextPressureAction { .. }) => {}
            AppEvent::System(SystemEvent::ToolRouterActivated {
                session_id,
                intent,
                tool_count,
            }) => {
                self.last_tool_router = Some(ToolRouterState {
                    session_id: session_id.clone(),
                    intent: intent.clone(),
                    tool_count: *tool_count,
                });
            }
            AppEvent::System(SystemEvent::ToolArgsRepaired { .. }) => {}
            AppEvent::System(SystemEvent::UnsafeSelfModChanged { enabled }) => {
                self.unsafe_selfmod_enabled = *enabled;
            }
            AppEvent::System(SystemEvent::MoaSelectionCompleted { report }) => {
                self.last_moa_selection = Some(report.clone());
            }
            AppEvent::System(SystemEvent::ModelInventoryUpdated(inventory)) => {
                self.model_inventory = inventory.clone();
                self.available_models = inventory.iter().map(|m| m.id.clone()).collect();

                // Only clear or update model_name if the inventory check actually returned something.
                // This prevents "flickering" to unloaded state during transient connection drops.
                if !inventory.is_empty() {
                    let embed = self.embedding_model.clone();
                    let loaded_chat = inventory
                        .iter()
                        .find(|m| {
                            m.loaded_instances > 0
                                && !crate::app_core::model_ids::is_embedding_model_id(&m.id, &embed)
                        })
                        .map(|m| m.id.clone());

                    match loaded_chat {
                        Some(id) => {
                            self.model_name = id;
                        }
                        None => {
                            // Inventory can lag; avoid clearing the loaded model name based only
                            // on a transient inventory snapshot. Explicit unload events clear it.
                        }
                    }
                }
            }
            AppEvent::System(SystemEvent::SessionSummaryUpdated(summary)) => {
                self.last_error = Some(format!("Summary updated: {}", summary));
            }
            AppEvent::System(SystemEvent::ConfigChanged(cfg)) => {
                self.embedding_model = cfg.vectordb.embedding_model.clone();
            }
            AppEvent::System(SystemEvent::IndexStarted) => {
                self.is_loading = true;
            }
            AppEvent::System(SystemEvent::IndexProgress {
                files_done,
                files_total,
                current_file,
            }) => {
                self.last_notice = Some(format!(
                    "Indexing: {}/{} — {}",
                    files_done, files_total, current_file
                ));
            }
            AppEvent::System(SystemEvent::IndexCompleted) => {
                self.is_loading = false;
            }
            AppEvent::System(SystemEvent::IndexFailed(err)) => {
                self.is_loading = false;
                self.last_error = Some(format!("Index failed: {}", err));
            }
            AppEvent::System(SystemEvent::DocsIngestStarted { total_files }) => {
                self.last_notice = Some(format!("Docs ingest started ({} files).", total_files));
            }
            AppEvent::System(SystemEvent::DocsIngestProgress {
                files_done,
                files_total,
                current_file,
            }) => {
                self.last_notice = Some(format!(
                    "Docs ingest: {}/{} — {}",
                    files_done, files_total, current_file
                ));
            }
            AppEvent::System(SystemEvent::DocsIngestCompleted { result }) => {
                self.last_notice = Some(format!("Docs ingest completed: {}", result));
            }
            AppEvent::System(SystemEvent::DocsIngestFailed { error }) => {
                self.last_error = Some(format!("Docs ingest failed: {}", error));
            }
            AppEvent::Domain(DomainEvent::MessageAdded(messages)) => {
                self.session_history.extend(messages.iter().cloned());
            }
            AppEvent::Domain(DomainEvent::MessageChunk(chunk)) => {
                let mut clean = chunk.to_string();
                // UI normalization: some providers emit leading newlines in the first delta.
                // Strip them so `ASSISTANT:` is directly above the response content.
                let strip_leading = match self.session_history.last() {
                    None => true,
                    Some(m) if m.role != "assistant" => true,
                    Some(m) if m.role == "assistant" && m.content.is_empty() => true,
                    _ => false,
                };
                if strip_leading {
                    clean = clean
                        .trim_start_matches(|c| c == '\n' || c == '\r')
                        .to_string();
                }

                if let Some(msg) = self.session_history.last_mut() {
                    if msg.role == "assistant" {
                        msg.content.push_str(&clean);
                    } else {
                        self.session_history.push(crate::llm::Message {
                            role: "assistant".into(),
                            content: clean,
                            tool_calls: None,
                            tool_call_id: None,
                            name: None,
                        });
                    }
                } else {
                    self.session_history.push(crate::llm::Message {
                        role: "assistant".into(),
                        content: clean,
                        tool_calls: None,
                        tool_call_id: None,
                        name: None,
                    });
                }
            }
            AppEvent::Domain(DomainEvent::MessageDone(content)) => {
                self.is_generating = false;
                if let Some(c) = content {
                    let trimmed = c
                        .trim_start_matches(|ch| ch == '\n' || ch == '\r')
                        .to_string();
                    match self.session_history.last_mut() {
                        None => {
                            self.session_history.push(crate::llm::Message {
                                role: "assistant".into(),
                                content: trimmed,
                                tool_calls: None,
                                tool_call_id: None,
                                name: None,
                            });
                        }
                        Some(msg) if msg.role != "assistant" => {
                            self.session_history.push(crate::llm::Message {
                                role: "assistant".into(),
                                content: trimmed,
                                tool_calls: None,
                                tool_call_id: None,
                                name: None,
                            });
                        }
                        Some(msg) => {
                            if msg.content.is_empty() {
                                msg.content = trimmed;
                            }
                        }
                    }
                }
                // Cap history
                if self.session_history.len() > 50 {
                    self.session_history
                        .drain(0..self.session_history.len() - 50);
                }
            }
            AppEvent::Domain(DomainEvent::MessageStop { content, .. }) => {
                self.is_generating = false;
                if let Some(c) = content {
                    let trimmed = c
                        .trim_start_matches(|ch| ch == '\n' || ch == '\r')
                        .to_string();
                    match self.session_history.last_mut() {
                        None => {
                            self.session_history.push(crate::llm::Message {
                                role: "assistant".into(),
                                content: trimmed,
                                tool_calls: None,
                                tool_call_id: None,
                                name: None,
                            });
                        }
                        Some(msg) if msg.role != "assistant" => {
                            self.session_history.push(crate::llm::Message {
                                role: "assistant".into(),
                                content: trimmed,
                                tool_calls: None,
                                tool_call_id: None,
                                name: None,
                            });
                        }
                        Some(msg) => {
                            if msg.content.is_empty() {
                                msg.content = trimmed;
                            }
                        }
                    }
                }
                // Cap history
                if self.session_history.len() > 50 {
                    self.session_history
                        .drain(0..self.session_history.len() - 50);
                }
            }
            AppEvent::Domain(DomainEvent::ToolCallStarted { name, args }) => {
                self.tool_call_log.push(ToolCallEntry {
                    name: name.clone(),
                    status: "running".to_string(),
                    elapsed_ms: None,
                    args: Some(args.clone()),
                });
                if self.tool_call_log.len() > 100 {
                    self.tool_call_log.drain(0..self.tool_call_log.len() - 100);
                }
            }
            AppEvent::Domain(DomainEvent::ToolCallCompleted {
                name, elapsed_ms, ..
            }) => {
                if let Some(entry) = self
                    .tool_call_log
                    .iter_mut()
                    .rev()
                    .find(|e| e.name == *name && e.status == "running")
                {
                    entry.status = "done".to_string();
                    entry.elapsed_ms = Some(*elapsed_ms);
                }
            }
            AppEvent::Domain(DomainEvent::ToolCallFailed { name, error, .. }) => {
                if let Some(entry) = self
                    .tool_call_log
                    .iter_mut()
                    .rev()
                    .find(|e| e.name == *name && e.status == "running")
                {
                    entry.status = format!("failed: {}", error);
                }
            }
            AppEvent::Domain(DomainEvent::ErrorOccurred(err)) => {
                self.last_error = Some(err.clone());
            }
            AppEvent::Domain(DomainEvent::AgentTurnComplete) => {
                self.is_generating = false;
            }
            AppEvent::Domain(DomainEvent::ChatStarted) => {
                self.is_generating = true;
            }
            AppEvent::Domain(DomainEvent::ChatContinued) => {
                self.is_generating = true;
            }
            AppEvent::Domain(DomainEvent::ToolResumed { .. }) => {
                self.is_generating = true;
            }
            AppEvent::Domain(DomainEvent::ToolCallsProposed { .. }) => {
                // The model paused to request tool calls; it's now waiting for either
                // auto-execution or user confirmation.
                self.is_generating = false;
            }
            AppEvent::Domain(DomainEvent::ToolPromptPresented { call, .. }) => {
                self.pending_tool_call = Some(call.clone());
                self.tool_confirm_index = 0;
            }
            AppEvent::Domain(DomainEvent::ToolPromptCleared { .. }) => {
                self.pending_tool_call = None;
                self.tool_confirm_index = 0;
            }
            AppEvent::Domain(DomainEvent::ToolDecisionConfirmed { .. }) => {
                self.pending_tool_call = None;
                self.tool_confirm_index = 0;
                self.is_generating = true;
            }
            AppEvent::Domain(DomainEvent::ToolDecisionDenied { .. }) => {
                self.pending_tool_call = None;
                self.tool_confirm_index = 0;
                self.is_generating = true;
            }
            AppEvent::Domain(DomainEvent::BeliefChallengeIssued { .. }) => {
                self.last_epistemic_event = Some("Challenge".to_string());
            }
            AppEvent::Domain(DomainEvent::ValidationRefused { .. }) => {
                self.last_epistemic_event = Some("RefuseValidation".to_string());
            }
            AppEvent::Domain(DomainEvent::ExternalVerificationRequested { .. }) => {
                self.last_epistemic_event = Some("ExternalizeVerification".to_string());
            }
            AppEvent::Domain(DomainEvent::DeescalationModeEntered {
                turns_remaining, ..
            }) => {
                self.last_epistemic_event = Some("Deescalate".to_string());
                self.deescalation_active = true;
                self.deescalation_turns_remaining = *turns_remaining;
            }
            AppEvent::Domain(DomainEvent::EpistemicRiskDetected { outcome, .. }) => {
                self.last_epistemic_event = Some(outcome.clone());
            }
            AppEvent::Domain(DomainEvent::EpistemicPolicyOverridden { .. }) => {
                self.deescalation_active = false;
                self.deescalation_turns_remaining = 0;
            }
            AppEvent::Domain(DomainEvent::VerifierVerdictRecorded { .. }) => {}
            AppEvent::System(SystemEvent::VerifierSidecarStarting) => {
                self.verifier_status =
                    crate::app_core::verifier_sidecar::VerifierSidecarStatus::Starting;
            }
            AppEvent::System(SystemEvent::VerifierSidecarOnline { model }) => {
                self.verifier_status =
                    crate::app_core::verifier_sidecar::VerifierSidecarStatus::Online {
                        model: model.clone(),
                    };
            }
            AppEvent::System(SystemEvent::VerifierSidecarOffline { reason }) => {
                self.verifier_status =
                    crate::app_core::verifier_sidecar::VerifierSidecarStatus::Offline {
                        reason: reason.clone(),
                    };
            }
            AppEvent::System(SystemEvent::VerifierCheckStarted { .. }) => {
                self.verifier_checking = true;
            }
            AppEvent::System(SystemEvent::VerifierCheckCompleted { .. }) => {
                self.verifier_checking = false;
            }
            AppEvent::System(SystemEvent::VerifierSidecarOutput { .. }) => {}
            AppEvent::UI(UIEvent::FocusChanged) => {}
            AppEvent::UI(UIEvent::SetFocus(focus)) => {
                self.ui.set_focus(*focus);
            }
            AppEvent::UI(UIEvent::SetPaneVisible { pane, visible }) => {
                self.ui.set_pane_visible(*pane, *visible);
            }
            AppEvent::UI(UIEvent::TogglePane(pane)) => {
                self.ui.toggle_pane(*pane);
            }
            AppEvent::UI(UIEvent::SetHelpScroll(scroll)) => {
                self.ui.help_scroll = *scroll;
            }
            AppEvent::UI(UIEvent::SetMcpCursor(cursor)) => {
                self.ui.mcp_cursor = *cursor;
            }
            AppEvent::UI(UIEvent::SetHealthScroll(scroll)) => {
                self.health_overlay.scroll = *scroll;
            }
            AppEvent::UI(UIEvent::HealthTabSet(idx)) => {
                self.health_overlay.set_tab_index(*idx);
            }
            AppEvent::UI(UIEvent::RedrawRequested) => {}
            AppEvent::UI(UIEvent::InputEdit(op)) => {
                use crate::app_core::input::InputEditOp;
                match op {
                    InputEditOp::InsertChar(c) => self.input_buffer.push(*c),
                    InputEditOp::InsertStr(s) => self.input_buffer.push_str(s),
                    InputEditOp::Backspace => {
                        self.input_buffer.pop();
                    }
                    InputEditOp::Clear => self.input_buffer.clear(),
                    InputEditOp::Set(s) => self.input_buffer = s.clone(),
                }
            }
            AppEvent::UI(UIEvent::InputSubmitted(_)) => {
                self.input_buffer.clear();
            }
            AppEvent::UI(UIEvent::ModelSelectionRequested) => {}
            AppEvent::UI(UIEvent::SessionListRequested) => {}
            AppEvent::UI(UIEvent::ConfigOpened) => {}
            AppEvent::UI(UIEvent::HelpToggled) => {}
            AppEvent::UI(UIEvent::QuitRequested) => {}
            AppEvent::UI(UIEvent::CancelGeneration) => {
                self.is_generating = false;
            }
            AppEvent::UI(UIEvent::ClearHistory) => {
                // Keep system prompt (first message), clear rest
                if self.session_history.len() > 1 {
                    self.session_history.truncate(1);
                }
            }
            AppEvent::UI(UIEvent::HistoryLoaded(history)) => {
                self.session_history = history.clone();
            }
            AppEvent::UI(UIEvent::ToolPromptIndexSet(i)) => {
                self.tool_confirm_index = (*i).min(2);
            }
            AppEvent::UI(UIEvent::ModelPromptPresented(model_id)) => {
                self.pending_model_change = Some(model_id.clone());
                self.model_unload_confirm_index = 0;
                self.model_declined_load = false;
            }
            AppEvent::UI(UIEvent::ModelPromptIndexSet(i)) => {
                self.model_unload_confirm_index = (*i).min(1);
            }
            AppEvent::UI(UIEvent::ModelPromptDeclined) => {
                self.model_declined_load = true;
                self.pending_model_change = None;
                self.model_unload_confirm_index = 0;
            }
            AppEvent::UI(UIEvent::ModelPromptCleared) => {
                self.pending_model_change = None;
                self.model_unload_confirm_index = 0;
                self.model_declined_load = false;
            }
            AppEvent::UI(UIEvent::MenuOpened) => {
                self.menu_is_open = true;
                self.menu_active = Some(0);
                self.menu_item = 0;
            }
            AppEvent::UI(UIEvent::MenuClosed) => {
                self.menu_is_open = false;
                self.menu_active = None;
                self.menu_item = 0;
            }
            AppEvent::UI(UIEvent::MenuNextMenu) => {
                if !self.menu_is_open {
                    self.menu_is_open = true;
                }
                let current = self.menu_active.unwrap_or(0);
                self.menu_active = Some(current.saturating_add(1));
                self.menu_item = 0;
            }
            AppEvent::UI(UIEvent::MenuPrevMenu) => {
                if !self.menu_is_open {
                    self.menu_is_open = true;
                }
                let current = self.menu_active.unwrap_or(0);
                self.menu_active = Some(current.saturating_sub(1));
                self.menu_item = 0;
            }
            AppEvent::UI(UIEvent::MenuNextItem) => {
                if !self.menu_is_open {
                    self.menu_is_open = true;
                    if self.menu_active.is_none() {
                        self.menu_active = Some(0);
                    }
                    self.menu_item = 0;
                } else {
                    self.menu_item = self.menu_item.saturating_add(1);
                }
            }
            AppEvent::UI(UIEvent::MenuPrevItem) => {
                if self.menu_is_open {
                    self.menu_item = self.menu_item.saturating_sub(1);
                }
            }
            AppEvent::System(SystemEvent::DocumentationStarted {
                total_files,
                total_symbols,
                already_skipped,
            }) => {
                self.doc_progress = Some(DocProgressState {
                    total_files: *total_files,
                    completed_files: 0,
                    current_file: String::new(),
                    current_symbol: String::new(),
                    total_symbols: *total_symbols,
                    completed_symbols: *already_skipped,
                    elapsed_ms: 0,
                    status: "running".to_string(),
                    file_timings: Vec::new(),
                });
            }
            AppEvent::System(SystemEvent::DocumentationProgress {
                total_files,
                completed_files,
                current_file,
                current_symbol,
                total_symbols,
                completed_symbols,
                elapsed_ms,
            }) => {
                if let Some(ref mut dp) = self.doc_progress {
                    dp.total_files = *total_files;
                    dp.completed_files = *completed_files;
                    dp.current_file = current_file.clone();
                    dp.current_symbol = current_symbol.clone();
                    dp.total_symbols = *total_symbols;
                    dp.completed_symbols = *completed_symbols;
                    dp.elapsed_ms = *elapsed_ms;
                    dp.status = "running".to_string();
                }
            }
            AppEvent::System(SystemEvent::DocumentationCompleted {
                documented,
                skipped,
                errors,
                total_ms,
            }) => {
                if let Some(ref mut dp) = self.doc_progress {
                    dp.status = format!(
                        "Done: {} documented, {} skipped, {} errors ({}ms)",
                        documented, skipped, errors, total_ms
                    );
                    dp.elapsed_ms = *total_ms;
                    self.doc_summary = Some(DocSummaryState {
                        documented: documented + skipped,
                        total_symbols: dp.total_symbols,
                    });
                }
            }
            AppEvent::System(SystemEvent::DocumentationFailed { error }) => {
                if let Some(ref mut dp) = self.doc_progress {
                    dp.status = format!("Failed: {}", error);
                }
            }
            AppEvent::System(SystemEvent::McpServerConnected {
                name,
                server_info,
                tool_count,
            }) => {
                if let Some(ref mut s) = self.mcp_servers.iter_mut().find(|s| s.name == *name) {
                    s.status = format!("Connected: {}", server_info);
                    s.error = None;
                } else {
                    self.mcp_servers.push(McpServerInfo {
                        name: name.clone(),
                        status: format!("Connected: {}", server_info),
                        tools: Vec::new(),
                        error: None,
                    });
                }
                let _ = tool_count;
            }
            AppEvent::System(SystemEvent::McpServerDisconnected { name }) => {
                if let Some(ref mut s) = self.mcp_servers.iter_mut().find(|s| s.name == *name) {
                    s.status = "Disconnected".to_string();
                }
            }
            AppEvent::System(SystemEvent::McpServerConnectionFailed { name, error }) => {
                if let Some(ref mut s) = self.mcp_servers.iter_mut().find(|s| s.name == *name) {
                    s.status = "Failed".to_string();
                    s.error = Some(error.clone());
                }
            }
            AppEvent::System(SystemEvent::McpToolDiscovered { server, tool_name }) => {
                if let Some(ref mut s) = self.mcp_servers.iter_mut().find(|s| s.name == *server) {
                    s.tools.push(tool_name.clone());
                }
            }
            AppEvent::System(SystemEvent::AuditTailLoaded { lines }) => {
                self.health_overlay.audit_tail = lines.clone();
                self.health_overlay.last_load_error = None;
            }
            AppEvent::System(SystemEvent::AuditTailLoadFailed { error }) => {
                self.health_overlay.last_load_error = Some(error.clone());
            }
        }
    }

    pub fn simulate(
        &self,
        command: &crate::app_core::commands::AgentCommand,
    ) -> crate::app_core::state::archon::StateDiff {
        use crate::app_core::commands::AgentCommand;
        match command {
            AgentCommand::LoadModel { model_id, .. } => crate::app_core::state::archon::StateDiff {
                model_name: Some(model_id.clone()),
                is_loading: Some(true),
                session_started: false,
                is_generating: None,
                is_none: false,
            },
            AgentCommand::UnloadModel { .. } => crate::app_core::state::archon::StateDiff {
                model_name: Some(String::new()),
                is_loading: None,
                session_started: false,
                is_generating: None,
                is_none: false,
            },
            AgentCommand::RefreshModels => crate::app_core::state::archon::StateDiff::none(),
            AgentCommand::CreateSession { .. } => crate::app_core::state::archon::StateDiff {
                model_name: None,
                is_loading: None,
                session_started: true,
                is_generating: None,
                is_none: false,
            },
            AgentCommand::ListSessions { .. } => crate::app_core::state::archon::StateDiff::none(),
            AgentCommand::LoadSession { .. } => crate::app_core::state::archon::StateDiff {
                model_name: None,
                is_loading: None,
                session_started: true,
                is_generating: None,
                is_none: false,
            },
            AgentCommand::DeleteSession { .. } => crate::app_core::state::archon::StateDiff {
                model_name: None,
                is_loading: None,
                session_started: false,
                is_generating: None,
                is_none: false,
            },
            AgentCommand::RenameSession { .. } => crate::app_core::state::archon::StateDiff {
                model_name: None,
                is_loading: None,
                session_started: false,
                is_generating: None,
                is_none: false,
            },
            AgentCommand::SaveMessage { .. } => crate::app_core::state::archon::StateDiff {
                model_name: None,
                is_loading: None,
                session_started: false,
                is_generating: None,
                is_none: false,
            },
            AgentCommand::IndexCodebase => crate::app_core::state::archon::StateDiff {
                model_name: None,
                is_loading: Some(true),
                session_started: false,
                is_generating: None,
                is_none: false,
            },
            AgentCommand::CancelGeneration => crate::app_core::state::archon::StateDiff {
                model_name: None,
                is_loading: None,
                session_started: false,
                is_generating: Some(false),
                is_none: false,
            },
            AgentCommand::StartChat { .. } => crate::app_core::state::archon::StateDiff {
                model_name: None,
                is_loading: None,
                session_started: false,
                is_generating: Some(true),
                is_none: false,
            },
            AgentCommand::CompleteChat { .. } => crate::app_core::state::archon::StateDiff::none(),
            AgentCommand::ExecuteTool { .. } => crate::app_core::state::archon::StateDiff::none(),
            AgentCommand::BeginToolBatch { .. } => {
                crate::app_core::state::archon::StateDiff::none()
            }
            AgentCommand::ToolBatchConfirm { .. } => crate::app_core::state::archon::StateDiff {
                model_name: None,
                is_loading: None,
                session_started: false,
                is_generating: Some(true),
                is_none: false,
            },
            AgentCommand::ToolBatchDeny { .. } => crate::app_core::state::archon::StateDiff {
                model_name: None,
                is_loading: None,
                session_started: false,
                is_generating: Some(true),
                is_none: false,
            },
            AgentCommand::LoadAuditTail { .. } => crate::app_core::state::archon::StateDiff::none(),
            AgentCommand::SetUnsafeSelfMod { .. } => {
                crate::app_core::state::archon::StateDiff::none()
            }
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct StateDiff {
    pub model_name: Option<String>,
    pub is_loading: Option<bool>,
    pub session_started: bool,
    pub is_generating: Option<bool>,
    pub is_none: bool,
}

impl StateDiff {
    pub fn none() -> Self {
        Self {
            is_none: true,
            ..Default::default()
        }
    }

    pub fn is_none(&self) -> bool {
        self.is_none
    }
}

#[cfg(test)]
#[path = "archon_tests/mod.rs"]
mod tests;
