#[allow(dead_code)]
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize)]
pub enum SystemEvent {
    StateSynced,
    StateUpdated,
    Connected(bool),
    ModelsAvailable(Vec<String>),
    ModelInventoryUpdated(Vec<crate::app_core::interfaces::LlmModelInfo>),
    ModelLoadStarted {
        model_id: String,
    },
    SessionStarted(String),
    SessionsListed(Vec<crate::app_core::state::session_list::SessionInfo>),
    ModelLoaded(String),
    ModelUnloaded(String),
    ModelLoadFailed {
        model_id: String,
        error: String,
    },
    NoticeIssued(String),
    MessageSaved {
        session_id: String,
    },
    SessionSummaryUpdated(String),
    ConfigChanged(crate::config::Config),
    IndexStarted,
    IndexProgress {
        files_done: usize,
        files_total: usize,
        current_file: String,
    },
    IndexCompleted,
    IndexFailed(String),
    DocsIngestStarted {
        total_files: usize,
    },
    DocsIngestProgress {
        files_done: usize,
        files_total: usize,
        current_file: String,
    },
    DocsIngestCompleted {
        result: String,
    },
    DocsIngestFailed {
        error: String,
    },
    DocumentationStarted {
        total_files: usize,
        total_symbols: usize,
        already_skipped: usize,
    },
    DocumentationProgress {
        total_files: usize,
        completed_files: usize,
        current_file: String,
        current_symbol: String,
        total_symbols: usize,
        completed_symbols: usize,
        elapsed_ms: u64,
    },
    DocumentationCompleted {
        documented: usize,
        skipped: usize,
        errors: usize,
        total_ms: u64,
    },
    DocumentationFailed {
        error: String,
    },
    McpServerConnected {
        name: String,
        server_info: String,
        tool_count: usize,
    },
    McpServerDisconnected {
        name: String,
    },
    McpServerConnectionFailed {
        name: String,
        error: String,
    },
    McpToolDiscovered {
        server: String,
        tool_name: String,
    },
    AuditTailLoaded {
        lines: Vec<crate::app_core::health_logs::AuditLogLine>,
    },
    AuditTailLoadFailed {
        error: String,
    },
    /// Phase-aware scheduling signal for the agent's LLM workload.
    /// Intended for observability (Health overlay) and future scheduling decisions.
    LlmPhaseChanged {
        phase: String,
    },
    StructuredContextInjected {
        scp_hash: String,
        file_count: usize,
        representation: String,
        supplement_blocks: usize,
        source: String, // "context_pipeline" | "resume" | "tool_call" | ...
    },
    ContextSummaryPersisted {
        session_id: String,
    },
    PromptAssemblyCompleted {
        session_id: String,
        snapshot: crate::app_core::prompt_assembly::AssemblyPlanSnapshot,
    },
    ContextSummaryFailed {
        reason: String,
    },
    ContextPressureAction {
        threshold_pct: u8, // 75 or 90
        actions: Vec<String>,
    },
    ToolRouterActivated {
        session_id: String,
        intent: String,
        tool_count: usize,
    },
    ToolArgsRepaired {
        session_id: String,
        repaired_count: usize,
    },
    UnsafeSelfModChanged {
        enabled: bool,
    },
    MoaSelectionCompleted {
        report: crate::app_core::multi_agent::moa_selfmod::MoaSelectionReport,
    },
    /// ADR-0021: verifier sidecar lifecycle events.
    VerifierSidecarStarting,
    VerifierSidecarOnline {
        model: String,
    },
    VerifierSidecarOffline {
        reason: String,
    },
    VerifierSidecarOutput {
        stream: String,
        line: String,
    },
    /// Verifier LLM call is in-flight for this session turn.
    VerifierCheckStarted {
        session_id: String,
    },
    /// Verifier LLM call completed (verdict emitted separately as VerifierVerdictRecorded).
    VerifierCheckCompleted {
        session_id: String,
    },
}

#[derive(Clone, Debug, Serialize)]
pub enum DomainEvent {
    MessageAdded(Vec<crate::llm::Message>),
    MessageChunk(String),
    MessageDone(Option<String>),
    MessageStop {
        content: Option<String>,
        reason: String,
    },
    ToolCallStarted {
        name: String,
        args: String,
    },
    ToolCallCompleted {
        name: String,
        args: String,
        result: String,
        elapsed_ms: u64,
    },
    ToolCallFailed {
        name: String,
        args: String,
        error: String,
    },
    ErrorOccurred(String),
    AgentTurnComplete,
    ChatStarted,
    ChatContinued,
    ToolResumed {
        tool_name: String,
        result: String,
    },
    ToolCallsProposed {
        session_id: String,
        calls: Vec<crate::agent::tools::ToolCall>,
    },
    /// Domain-owned fact: the sovereign core is prompting the user about a tool call.
    ///
    /// This is emitted by the core when the tool policy requires confirmation; it is persisted
    /// in the audit log and can be replayed to reconstruct UI state.
    ToolPromptPresented {
        session_id: String,
        call: crate::agent::tools::ToolCall,
    },
    /// Domain-owned fact: the current tool prompt is no longer active.
    ///
    /// In practice this is usually implied by `ToolDecision*`, but a dedicated event is useful
    /// when resetting/overwriting prompts during batch transitions.
    ToolPromptCleared {
        session_id: String,
    },
    /// A user decision about a proposed tool call (captured as a domain fact for auditing/replay).
    ///
    /// UI-originating, domain-categorized fact: the user has decided whether to execute a proposed
    /// tool call. This is domain-owned for auditing/replay, even though it is initiated via UI input.
    ToolDecisionConfirmed {
        session_id: String,
        call: crate::agent::tools::ToolCall,
        allow_session: bool,
    },
    ToolDecisionDenied {
        session_id: String,
        call: crate::agent::tools::ToolCall,
    },
    // --- Epistemic policy events (ADR-0019) ---
    EpistemicRiskDetected {
        session_id: String,
        /// Serialized PolicyOutcome variant name (e.g. "Challenge", "Deescalate").
        outcome: String,
        triggers: Vec<crate::app_core::epistemic_policy::TriggerReason>,
    },
    BeliefChallengeIssued {
        session_id: String,
        triggers: Vec<crate::app_core::epistemic_policy::TriggerReason>,
    },
    ValidationRefused {
        session_id: String,
        triggers: Vec<crate::app_core::epistemic_policy::TriggerReason>,
    },
    ExternalVerificationRequested {
        session_id: String,
        suggested_paths: Vec<String>,
    },
    DeescalationModeEntered {
        session_id: String,
        triggers: Vec<crate::app_core::epistemic_policy::TriggerReason>,
        turns_remaining: usize,
    },
    EpistemicPolicyOverridden {
        session_id: String,
        operator_reason: String,
    },
    /// Phase-3 verifier verdict (ADR-0019 / ADR-0021): recorded after each high-risk turn
    /// where the verifier sidecar was consulted.
    VerifierVerdictRecorded {
        session_id: String,
        /// "Approve", "RejectRequireChallenge", or "RejectRequireExternalize"
        verdict: String,
        /// True when the verifier rejected and a second LLM call was made to produce a corrected response.
        reprompted: bool,
    },
}

#[derive(Clone, Debug, Serialize)]
pub enum UIEvent {
    FocusChanged,
    SetFocus(crate::app_core::state::focus::Focus),
    SetPaneVisible {
        pane: crate::app_core::state::ui_chrome::PaneId,
        visible: bool,
    },
    TogglePane(crate::app_core::state::ui_chrome::PaneId),
    SetHelpScroll(u16),
    SetMcpCursor(usize),
    SetHealthScroll(u16),
    /// Set health overlay active tab (0..N). Reducer clamps.
    HealthTabSet(usize),
    ToolPromptIndexSet(usize),
    ModelPromptPresented(String),
    ModelPromptIndexSet(usize),
    ModelPromptDeclined,
    ModelPromptCleared,
    MenuOpened,
    MenuClosed,
    MenuNextMenu,
    MenuPrevMenu,
    MenuNextItem,
    MenuPrevItem,
    RedrawRequested,
    InputEdit(crate::app_core::input::InputEditOp),
    InputSubmitted(String),
    ModelSelectionRequested,
    SessionListRequested,
    ConfigOpened,
    HelpToggled,
    QuitRequested,
    CancelGeneration,
    ClearHistory,
    HistoryLoaded(Vec<crate::llm::Message>),
}

#[derive(Clone, Debug)]
pub enum AppEvent {
    System(SystemEvent),
    Domain(DomainEvent),
    UI(UIEvent),
}

impl AppEvent {
    pub fn category(&self) -> &'static str {
        match self {
            AppEvent::System(_) => "system",
            AppEvent::Domain(_) => "domain",
            AppEvent::UI(_) => "ui",
        }
    }
}

impl Serialize for AppEvent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("category", self.category())?;
        match self {
            AppEvent::System(e) => map.serialize_entry("event", e)?,
            AppEvent::Domain(e) => map.serialize_entry("event", e)?,
            AppEvent::UI(e) => map.serialize_entry("event", e)?,
        }
        map.end()
    }
}

impl<'de> Deserialize<'de> for AppEvent {
    fn deserialize<D: serde::Deserializer<'de>>(_deserializer: D) -> Result<Self, D::Error> {
        Err(serde::de::Error::custom(
            "AppEvent deserialization not supported",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_event_serialization_preserves_structured_payloads() {
        let event = AppEvent::System(SystemEvent::MoaSelectionCompleted {
            report: crate::app_core::multi_agent::moa_selfmod::MoaSelectionReport {
                candidate_count: 2,
                selected_index: 1,
                selected_size_est: 3,
                selected_temperature: Some(0.85),
                discarded_no_toolcall: 0,
                discarded_invalid_tool_count: 1,
                discarded_wrong_tool: 0,
                discarded_schema_invalid: 0,
                candidates: Vec::new(),
            },
        });

        let value = serde_json::to_value(event).expect("serialize AppEvent");
        let report = value
            .get("event")
            .and_then(|v| v.get("MoaSelectionCompleted"))
            .and_then(|v| v.get("report"))
            .expect("structured report payload");

        assert_eq!(
            report.get("selected_index").and_then(|v| v.as_u64()),
            Some(1)
        );
        assert_eq!(
            report
                .get("discarded_invalid_tool_count")
                .and_then(|v| v.as_u64()),
            Some(1)
        );
    }
}
