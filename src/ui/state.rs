use crate::app_core::health_logs::AuditLogLine;
use crate::app_core::state::archon::{ArchonState, DocProgressState, DocSummaryState};
use crate::llm::Message;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UIState {
    pub connected: bool,
    pub model_name: String,
    pub loaded_model_id: Option<String>,
    pub model_loaded: bool,
    pub session_id: String,
    pub chat_history: Vec<Message>,
    pub session_name: String,
    pub generating: bool,
    pub loading: bool,
    pub input_buffer: String,
    pub focus: String,
    pub show_terminal: bool,
    pub show_artifacts: bool,
    pub show_tree: bool,
    pub show_debug: bool,
    pub show_help: bool,
    pub show_sessions: bool,
    pub show_config: bool,
    pub show_security: bool,
    pub debug_output: String,
    pub debug_autoscroll: bool,
    pub artifact_content: String,
    pub artifact_language: String,
    pub artifact_path: String,
    pub tool_call_log: Vec<UIToolCallEntry>,
    pub pending_tool_call: Option<UIToolCall>,
    pub pending_model_change: Option<String>,
    pub available_models: Vec<String>,
    pub available_sessions: Vec<(String, String, String)>,
    pub error_message: Option<String>,
    pub needs_redraw: bool,
    pub should_quit: bool,
    pub context_tokens_used: usize,
    pub context_max: usize,
    pub context_safety_margin: usize,
    pub qdrant_healthy: Option<bool>,
    pub show_host: bool,
    pub host: String,
    pub port: u16,
    pub reasoning_mode: bool,
    pub executing_tool_name: Option<String>,
    pub tool_confirm_index: usize,
    pub unload_confirm_index: usize,
    pub session_cursor: usize,
    pub session_delete_mode: bool,
    pub session_delete_confirm: bool,
    pub sessions_marked: Vec<bool>,
    pub debug_scroll: u16,
    pub chat_history_text: String,
    pub chat_cursor: usize,
    pub chat_scroll: u16,
    pub chat_selection: Option<(usize, usize)>,
    // Phase 1-2: Additional UI fields
    pub help_scroll: u16,
    pub security_cursor: usize,
    pub executing_tool_elapsed_ms: Option<u64>,
    pub host_input_buffer: String,
    pub config_cursor: usize,
    pub config_scroll: u16,
    pub config_list_page: usize,
    pub config_focus: String,
    pub config_editing: bool,
    pub config_button_cursor: usize,
    pub config_restart_required: bool,
    pub session_delete_confirm_sel: usize,
    pub chat_auto_scroll: bool,
    pub show_plan: bool,
    pub show_health: bool,
    pub health_tab: usize,
    pub health_scroll: u16,
    pub health_audit_tail: Vec<AuditLogLine>,
    pub health_last_load_error: Option<String>,
    pub latest_eval_id: Option<String>,
    pub latest_eval_run_id: Option<String>,
    pub latest_eval_passed: Option<bool>,
    pub latest_eval_score: Option<f64>,
    pub latest_eval_updated_at: Option<String>,
    pub latest_eval_summary: Option<String>,
    pub latest_eval_trend_status: Option<String>,
    pub latest_eval_sample_count: Option<usize>,
    pub latest_eval_result_path: Option<String>,
    pub latest_eval_analysis_path: Option<String>,
    // Phase 3: Simple artifact/config editor fields
    pub artifact_title: String,
    pub config_edit_field: String,
    pub config_edit_buffer: String,
    pub config_edit_cursor: usize,
    pub config_edit_scroll: u16,
    pub doc_progress: Option<DocProgressState>,
    pub doc_summary: Option<DocSummaryState>,
    pub mcp_servers: Vec<UIMcpServer>,
    pub last_toks_per_sec: Option<f32>,
    pub security_edit_mode: bool,
    pub security_edit_buffer: String,
    pub llm_phase: Option<String>,
    pub last_scp_hash: Option<String>,
    pub last_scp_file_count: Option<usize>,
    pub last_scp_representation: Option<String>,
    pub last_scp_supplement_blocks: Option<usize>,
    pub unsafe_selfmod_enabled: bool,
    pub moa_last_selection: Option<String>,
    pub verifier_status: crate::app_core::verifier_sidecar::VerifierSidecarStatus,
    pub verifier_checking: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UIMcpServer {
    pub name: String,
    pub status: String,
    pub tools: Vec<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UIToolCallEntry {
    pub name: String,
    pub status: String,
    pub elapsed_ms: Option<u64>,
    pub args: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UIToolCall {
    pub name: String,
    pub args: String,
}

impl UIState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn sync_from_archon(&mut self, archon_state: &ArchonState) {
        self.connected = archon_state.connected;
        self.model_name = archon_state.model_name.clone();
        self.model_loaded = !archon_state.model_name.is_empty();
        self.generating = archon_state.is_generating;
        self.loading = archon_state.is_loading;
        if let Some(ref err) = archon_state.last_error {
            self.error_message = Some(err.clone());
        }
        self.available_models = archon_state.available_models.clone();
        if let Some(ref sid) = archon_state.active_session_id {
            self.session_id = sid.clone();
        }
        self.tool_call_log = archon_state
            .tool_call_log
            .iter()
            .map(|e| UIToolCallEntry {
                name: e.name.clone(),
                status: e.status.clone(),
                elapsed_ms: e.elapsed_ms,
                args: e.args.clone(),
            })
            .collect();
        self.doc_progress = archon_state.doc_progress.clone();
        self.llm_phase = archon_state.llm_phase.clone();
        self.last_scp_hash = archon_state
            .last_structured_context
            .as_ref()
            .map(|s| s.scp_hash.clone());
        self.last_scp_file_count = archon_state
            .last_structured_context
            .as_ref()
            .map(|s| s.file_count);
        self.last_scp_representation = archon_state
            .last_structured_context
            .as_ref()
            .map(|s| s.representation.clone());
        self.last_scp_supplement_blocks = archon_state
            .last_structured_context
            .as_ref()
            .map(|s| s.supplement_blocks);
        self.unsafe_selfmod_enabled = archon_state.unsafe_selfmod_enabled;
    }
}
