use self::docs_ingest_ui::{DocsIngestField, DocsIngestPickerState};
use crate::agent::tools::ToolCall;
use crate::app_core::archon::ArchonManager;
use crate::app_core::commands::AgentCommand;
use crate::app_core::events::{AppEvent, SystemEvent, UIEvent};
use crate::app_core::state::model::UIModelState;
use crate::config::Config;
use crate::storage::Storage;
use crate::ui::artifact::Artifact;
use crate::ui::menu::{MenuAction, MenuBar};
use crate::ui::state::UIState;
use crate::ui::theme::Theme;
use crate::ui::theme_manager::ThemeManager;
use crate::ui::tool_log::ToolLogEntry;
use crate::vectordb::VectorDb;
use anyhow::Result;
use arboard::Clipboard;
use crossterm::event::{KeyCode, KeyEvent};
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::sync::Arc;
mod config_ui;
mod docs_ingest_ui;
mod draw;
mod eval_status;
mod input_handlers;
mod key_router;
mod memory_context;
mod menu_state;
mod moa;
mod tree_input;
pub use crate::app_core::state::focus::Focus;
pub(crate) use menu_state::apply_menu_state;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ModelSelectionDecision {
    ActivateAlreadyLoaded,
    PromptUnloadAndLoad,
    LoadDirect,
}
fn decide_model_selection(
    inventory: &[crate::app_core::interfaces::LlmModelInfo],
    target_model_id: &str,
    embedding_model_id: &str,
) -> ModelSelectionDecision {
    let target_loaded = inventory
        .iter()
        .find(|m| crate::app_core::model_ids::ids_fuzzy_match(&m.id, target_model_id))
        .map(|m| m.loaded_instances > 0)
        .unwrap_or(false);
    if target_loaded {
        return ModelSelectionDecision::ActivateAlreadyLoaded;
    }

    let any_chat_loaded = inventory.iter().any(|m| {
        m.loaded_instances > 0
            && !crate::app_core::model_ids::is_embedding_model_id(&m.id, embedding_model_id)
    });
    if any_chat_loaded {
        ModelSelectionDecision::PromptUnloadAndLoad
    } else {
        ModelSelectionDecision::LoadDirect
    }
}
#[derive(Deserialize)]
struct SnippetManifest {
    name: String,
    text: String,
}

#[derive(Clone, Debug)]
pub struct Snippet {
    pub name: String,
    pub text: String,
}

pub struct App {
    pub menu_bar: MenuBar,
    pub host_input_buffer: String,
    docs_ingest_root_buffer: String,
    docs_ingest_crate_buffer: String,
    docs_ingest_embed: bool,
    docs_ingest_scope: String, // "global" | "project"
    docs_ingest_field: DocsIngestField,
    docs_ingest_status: Option<String>,
    docs_ingest_picker: Option<DocsIngestPickerState>,
    docs_ingest_running: bool,
    docs_ingest_files_done: usize,
    docs_ingest_files_total: usize,
    docs_ingest_current_file: String,
    pub artifact_state: crate::app_core::state::artifact::ArtifactState,
    pub debug_state: crate::app_core::state::debug::DebugState,
    pub should_quit: bool,
    pub ctrl_k_prefix: bool,
    pub active_plan: crate::agent::plan::SharedPlan,
    /// Incremented every draw call; used for animations (spinner, generating dots).
    frame_count: u64,
    /// Set true whenever something changes; cleared after draw(). Main loop skips draw when false.
    pub needs_redraw: bool,
    pub input_pane: crate::app_core::state::input_pane::InputPaneState,
    pub config: Config,
    pub config_path: PathBuf,
    pub theme_manager: ThemeManager,
    pub session_id: String,
    pub vectordb: Option<VectorDb>,
    pub connected: bool,
    /// None = Qdrant not configured; Some(true) = reachable; Some(false) = unreachable
    pub qdrant_healthy: Option<bool>,

    // Tool Call state
    pub tool_state: crate::app_core::state::tool::ToolState,
    pub tool_pane_state: crate::app_core::state::tool_pane::ToolPaneState,

    // Model state
    pub model_state: UIModelState,

    // Clipboard
    pub clipboard: Option<Clipboard>,

    // Pane layout state
    pub pane_layout: crate::ui::pane_layout::PaneLayoutState,
    pub pane_renderer: crate::ui::render::PaneLayoutRenderer,

    pub security_cursor: usize,
    pub session_list: crate::app_core::state::session_list::SessionListState,
    pub config_editor: crate::app_core::state::config_editor::ConfigEditorState,

    // UI state for chat and focus
    pub focus: Focus,

    // Pane navigation memory
    last_center_focus: Focus,
    last_right_focus: Focus,

    // Snippets loaded from ~/.config/omen/snippets/
    pub snippets: Vec<Snippet>,

    // Archon Architecture: orchestrator for commands, events, and state (Sovereign)
    pub archon: Arc<ArchonManager>,
    pub ui_state: UIState,

    // MCP Architecture
    pub mcp_manager: Option<Arc<crate::mcp::MCPClientManager>>,

    // Sovereign: cached overlay state derived from ArchonState.
    pub health_overlay: crate::app_core::state::health_overlay::HealthOverlayState,
    pub(crate) eval_cache: eval_status::EvalCache,

    last_archon_error_logged: Option<String>,
    last_archon_notice_logged: Option<String>,
    last_archon_input_buffer: String,
    last_archon_session_id: Option<String>,
}

impl App {
    fn save_config(&mut self) {
        if let Err(e) = self.config.save_to(&self.config_path) {
            self.log_msg("error", "Config", &format!("Failed to save config: {}", e));
        }
        self.publish_event(AppEvent::UI(UIEvent::MenuClosed)); // Existing behavior in many places
        self.publish_event(AppEvent::System(
            crate::app_core::events::SystemEvent::ConfigChanged(self.config.clone()),
        ));
    }

    fn load_snippets(dir: &Path) -> Vec<Snippet> {
        let mut snippets = Vec::new();
        let entries = match std::fs::read_dir(dir) {
            Ok(e) => e,
            Err(_) => return snippets,
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("yaml") {
                continue;
            }
            let content = match std::fs::read_to_string(&path) {
                Ok(c) => c,
                Err(_) => continue,
            };
            let manifest: SnippetManifest = match serde_yaml::from_str(&content) {
                Ok(m) => m,
                Err(_) => continue,
            };
            snippets.push(Snippet {
                name: manifest.name,
                text: manifest.text,
            });
        }
        snippets.sort_by(|a, b| a.name.cmp(&b.name));
        snippets
    }

    pub async fn new(
        config: Config,
        config_path: PathBuf,
        themes_dir: PathBuf,
        storage: Arc<dyn Storage>,
        archon: Arc<ArchonManager>,
    ) -> Result<Self> {
        let cb = Clipboard::new().ok();
        let theme_manager = ThemeManager::new(themes_dir, &config.ui.theme);
        let baseline_storage = config.storage.clone();
        let active_plan = archon
            .registry
            .command_bus
            .session_active_plan()
            .await
            .unwrap_or_else(|_| std::sync::Arc::new(parking_lot::Mutex::new(None)));
        let snippets = if config.snippets.enabled {
            if let Ok(dir) = crate::paths::snippets_dir() {
                Self::load_snippets(&dir)
            } else {
                Vec::new()
            }
        } else {
            Vec::new()
        };
        let vectordb = if config.vectordb.enabled {
            Some(VectorDb::new(
                config.vectordb.clone(),
                crate::llm::openai_compat::OpenAiCompatClient::new(config.llm.clone()),
            ))
        } else {
            None
        };

        // Create initial session via legacy storage (will be migrated to Archon)
        let session_id = storage
            .create_session("New Session", &config.llm.model)
            .await?;
        let history = archon
            .registry
            .command_bus
            .session_history()
            .await
            .unwrap_or_default();
        for msg in &history {
            let _ = storage.save_message(&session_id, msg).await;
        }

        let pane_layout = crate::ui::pane_layout::PaneLayoutState::from_config(&config);
        let host_buf = format!("{}:{}", config.llm.host, config.llm.port);

        let mut app = Self {
            menu_bar: {
                let mut m = MenuBar::default_menus();
                m.set_security_confirmation_status(config.security.require_confirmation);
                m.set_restrict_to_cwd_status(config.security.restrict_to_cwd);
                m
            },
            host_input_buffer: host_buf,
            docs_ingest_root_buffer: String::new(),
            docs_ingest_crate_buffer: "lazarus".to_string(),
            docs_ingest_embed: true,
            docs_ingest_scope: "global".to_string(),
            docs_ingest_field: DocsIngestField::Root,
            docs_ingest_status: None,
            docs_ingest_picker: None,
            docs_ingest_running: false,
            docs_ingest_files_done: 0,
            docs_ingest_files_total: 0,
            docs_ingest_current_file: String::new(),
            artifact_state: crate::app_core::state::artifact::ArtifactState::new(),
            debug_state: crate::app_core::state::debug::DebugState::new(),
            should_quit: false,
            ctrl_k_prefix: false,
            active_plan,
            frame_count: 0,
            needs_redraw: true,
            input_pane: crate::app_core::state::input_pane::InputPaneState::new(),
            config,
            config_path,
            theme_manager,
            session_id: session_id.clone(),
            vectordb,
            connected: false,
            qdrant_healthy: None,
            tool_state: crate::app_core::state::tool::ToolState::new(),
            tool_pane_state: crate::app_core::state::tool_pane::ToolPaneState::default(),
            model_state: UIModelState::default(),
            clipboard: cb,
            pane_layout,
            pane_renderer: crate::ui::render::PaneLayoutRenderer::new(),
            security_cursor: 0,
            session_list: crate::app_core::state::session_list::SessionListState::new(),
            config_editor: {
                use crate::app_core::state::config_editor::ConfigEditorState;
                let mut state = ConfigEditorState::new();
                state.baseline_storage = baseline_storage;
                state
            },

            focus: Focus::Input,

            last_center_focus: Focus::Input,
            last_right_focus: Focus::Artifact,

            snippets,
            archon,
            ui_state: UIState::new(),
            mcp_manager: None,
            health_overlay: crate::app_core::state::health_overlay::HealthOverlayState::default(),
            eval_cache: eval_status::EvalCache::default(),
            last_archon_error_logged: None,
            last_archon_notice_logged: None,
            last_archon_input_buffer: String::new(),
            last_archon_session_id: None,
        };

        // Initialize sovereign UI chrome state from config.
        {
            let mut state = app.archon.state.lock().await;
            state.ui = crate::app_core::state::ui_chrome::UiChromeState::from_config(&app.config);
        }

        // Load documentation summary from disk so the Artifact panel shows the count on startup.
        {
            let summary_path = std::env::current_dir()
                .unwrap_or_default()
                .join("DOCUMENTATION")
                .join(".summary.json");
            if let Ok(text) = std::fs::read_to_string(&summary_path) {
                if let Ok(val) = serde_json::from_str::<serde_json::Value>(&text) {
                    let documented = val["documented"].as_u64().unwrap_or(0) as usize;
                    let total = val["total"].as_u64().unwrap_or(0) as usize;
                    if documented > 0 || total > 0 {
                        app.ui_state.doc_summary =
                            Some(crate::app_core::state::archon::DocSummaryState {
                                documented,
                                total_symbols: total,
                            });
                    }
                }
            }
        }

        app.update_menu_state();
        app.refresh_themes();
        app.publish_event(AppEvent::System(
            crate::app_core::events::SystemEvent::ConfigChanged(app.config.clone()),
        ));
        Ok(app)
    }

    pub fn set_mcp_manager(&mut self, mcp: Arc<crate::mcp::MCPClientManager>) {
        self.mcp_manager = Some(mcp);
    }

    pub fn publish_event(&self, event: AppEvent) {
        let _ = self.archon.registry.event_bus.publish(event);
    }

    /// Rebuild the browse-tab tool list from the ToolRegistry schemas.
    /// Called whenever the ToolPane gains focus or MCP tools change.
    pub fn refresh_tool_pane_browse_list(&mut self) {
        use crate::app_core::state::tool_pane::UIToolDef;
        let schemas = self.archon.registry.tools.get_schemas();
        self.tool_pane_state.tools = schemas
            .into_iter()
            .filter_map(|s| {
                let func = s.get("function")?;
                let name = func.get("name")?.as_str()?.to_string();
                let description = func
                    .get("description")
                    .and_then(|d| d.as_str())
                    .unwrap_or("")
                    .to_string();
                Some(UIToolDef {
                    name,
                    description,
                    schema: s,
                })
            })
            .collect();
    }

    pub fn ui_set_focus(&self, focus: Focus) {
        self.publish_event(AppEvent::UI(UIEvent::SetFocus(focus)));
    }

    pub fn ui_set_pane_visible(
        &self,
        pane: crate::app_core::state::ui_chrome::PaneId,
        visible: bool,
    ) {
        self.publish_event(AppEvent::UI(UIEvent::SetPaneVisible { pane, visible }));
    }

    pub fn ui_toggle_pane(&self, pane: crate::app_core::state::ui_chrome::PaneId) {
        self.publish_event(AppEvent::UI(UIEvent::TogglePane(pane)));
    }

    pub fn ui_set_help_scroll(&self, scroll: u16) {
        self.publish_event(AppEvent::UI(UIEvent::SetHelpScroll(scroll)));
    }

    pub fn ui_set_mcp_cursor(&self, cursor: usize) {
        self.publish_event(AppEvent::UI(UIEvent::SetMcpCursor(cursor)));
    }

    pub async fn dispatch_command(
        &self,
        command: AgentCommand,
    ) -> Result<(), crate::app_core::interfaces::DomainError> {
        self.archon.dispatch(command).await
    }

    /// Read generating state from ArchonState (single source of truth)
    pub fn is_generating(&self) -> bool {
        self.ui_state.generating
    }

    /// Sync UI fields from ArchonState after events have been processed.
    /// Call this in the main loop before drawing to ensure the UI reflects
    /// the latest state from the event bus.
    pub async fn sync_from_archon_state(&mut self) {
        let (
            active_session_id,
            model_name,
            connected,
            available_models,
            model_inventory,
            model_loading_id,
            ui_chrome,
            sessions,
            input_buffer,
            pending_tool_call,
            tool_confirm_index,
            pending_model_change,
            model_unload_confirm_index,
            model_declined_load,
            menu_is_open,
            menu_active,
            menu_item,
            is_generating,
            last_error,
            last_notice,
            tool_call_log,
            session_history,
            health_overlay,
            doc_progress,
            doc_summary,
            unsafe_selfmod_enabled,
            last_moa_selection,
            verifier_status,
            verifier_checking,
        ) = {
            let state = self.archon.state.lock().await;
            (
                state.active_session_id.clone(),
                state.model_name.clone(),
                state.connected,
                state.available_models.clone(),
                state.model_inventory.clone(),
                state.model_loading_id.clone(),
                state.ui.clone(),
                state.sessions.clone(),
                state.input_buffer.clone(),
                state.pending_tool_call.clone(),
                state.tool_confirm_index,
                state.pending_model_change.clone(),
                state.model_unload_confirm_index,
                state.model_declined_load,
                state.menu_is_open,
                state.menu_active,
                state.menu_item,
                state.is_generating,
                state.last_error.clone(),
                state.last_notice.clone(),
                state.tool_call_log.clone(),
                state.session_history.clone(),
                state.health_overlay.clone(),
                state.doc_progress.clone(),
                state.doc_summary.clone(),
                state.unsafe_selfmod_enabled,
                state.last_moa_selection.clone(),
                state.verifier_status.clone(),
                state.verifier_checking,
            )
        };

        let archon_session_changed = active_session_id != self.last_archon_session_id;
        self.last_archon_session_id = active_session_id.clone();

        if let Some(sid) = active_session_id {
            self.session_id = sid;
        }
        self.model_state.loaded_id = if model_name.is_empty() {
            None
        } else {
            Some(model_name)
        };
        self.connected = connected;
        if !available_models.is_empty() {
            self.model_state.available = available_models;
        }

        // Sync UI chrome from ArchonState (single source of truth).
        self.focus = ui_chrome.focus;
        self.last_center_focus = ui_chrome.last_center_focus;
        self.last_right_focus = ui_chrome.last_right_focus;
        self.pane_layout.show_terminal = ui_chrome.show_terminal;
        self.pane_layout.show_artifacts = ui_chrome.show_artifacts;
        self.pane_layout.show_tree = ui_chrome.show_tree;
        self.pane_layout.show_debug = ui_chrome.show_debug;
        self.pane_layout.show_host = ui_chrome.show_host;
        self.pane_layout.show_security = ui_chrome.show_security;
        self.pane_layout.show_help = ui_chrome.show_help;
        self.pane_layout.show_sessions = ui_chrome.show_sessions;
        self.pane_layout.show_mcp_servers = ui_chrome.show_mcp_servers;
        self.pane_layout.show_config = ui_chrome.show_config;
        self.pane_layout.show_plan = ui_chrome.show_plan;
        self.pane_layout.show_health = ui_chrome.show_health;
        self.pane_layout.help_scroll = ui_chrome.help_scroll;
        self.pane_layout.mcp_cursor = ui_chrome.mcp_cursor;
        self.pane_layout.health_scroll = health_overlay.scroll;

        // Sync tool confirm overlay from ArchonState
        self.tool_state.pending_tool_call = pending_tool_call;
        self.tool_state.tool_confirm_index = tool_confirm_index;

        // Sync model prompt overlay from ArchonState
        self.model_state.pending_change = pending_model_change.clone();
        self.model_state.unload_confirm_index = model_unload_confirm_index;
        self.model_state.declined_load = model_declined_load;

        // Menu open/selection is sovereign; App clamps to local menu definitions.
        self.menu_bar.is_open = menu_is_open;
        self.menu_bar.active_menu =
            menu_active.map(|i| i.min(self.menu_bar.menus.len().saturating_sub(1)));
        if let Some(mi) = self.menu_bar.active_menu {
            let items_len = self.menu_bar.menus[mi].items.len();
            self.menu_bar.active_item = menu_item.min(items_len.saturating_sub(1));
        } else {
            self.menu_bar.active_item = 0;
        }

        // Model-load prompt is UI glue, but the prompt state itself is sovereign.
        // Derive whether to present the prompt and emit the "present" event once.
        let loaded_any_count: usize = model_inventory.iter().map(|m| m.loaded_instances).sum();
        if self.connected
            && loaded_any_count == 0
            && model_loading_id.is_none()
            && self.model_state.loaded_id.is_none()
            && !model_declined_load
            && pending_model_change.is_none()
        {
            self.publish_event(AppEvent::UI(UIEvent::ModelPromptPresented(
                self.config.llm.model.clone(),
            )));
            self.publish_event(AppEvent::UI(UIEvent::ModelPromptIndexSet(0)));
        }

        self.ui_state.unsafe_selfmod_enabled = unsafe_selfmod_enabled;
        self.ui_state.moa_last_selection = last_moa_selection
            .as_ref()
            .map(crate::app::moa::format_moa_selection);
        self.update_menu_state();
        if let Some(err) = last_error.clone().filter(|e| !e.trim().is_empty()) {
            if self.last_archon_error_logged.as_deref() != Some(&err) {
                self.log_msg("error", "Archon", &err);
                self.last_archon_error_logged = Some(err);
            }
        }
        if let Some(msg) = last_notice.clone().filter(|m| !m.trim().is_empty()) {
            if self.last_archon_notice_logged.as_deref() != Some(&msg) {
                self.log_msg("warn", "Archon", &msg);
                self.last_archon_notice_logged = Some(msg);
            }
        }
        if !tool_call_log.is_empty() {
            self.tool_state.tool_call_log = tool_call_log
                .iter()
                .map(|e| ToolLogEntry {
                    name: e.name.clone(),
                    elapsed: e.elapsed_ms.map(|ms| std::time::Duration::from_millis(ms)),
                    done: e.status == "done",
                    args: e.args.clone(),
                })
                .collect();
        }

        self.health_overlay = health_overlay;
        self.ui_state.doc_progress = doc_progress;
        if doc_summary.is_some() {
            self.ui_state.doc_summary = doc_summary;
        }

        // Sync session history from ArchonState (single source of truth)
        if session_history != self.ui_state.chat_history {
            self.ui_state.chat_history = session_history;
            self.invalidate_history_cache();
        }

        // Sync sessions inventory from ArchonState
        if sessions.available != self.session_list.available {
            self.session_list.available = sessions.available;
            self.session_list.cursor = self
                .session_list
                .cursor
                .min(self.session_list.available.len().saturating_sub(1));
            self.session_list.marked = vec![false; self.session_list.available.len()];
        }

        // Keep optimistic local edits until Archon actually advances or switches sessions.
        // The draw loop can run before the async reducer consumes the latest InputEdit event.
        let should_apply_archon_input = should_apply_archon_input_buffer(
            &self.last_archon_input_buffer,
            &self.input_pane.input_buffer,
            &input_buffer,
            archon_session_changed,
        );
        self.last_archon_input_buffer = input_buffer.clone();
        if should_apply_archon_input {
            self.input_pane.input_buffer = input_buffer;
            self.input_pane.clamp_cursor();
        }

        // Sync is_generating from ArchonState
        self.ui_state.generating = is_generating;
        self.ui_state.verifier_status = verifier_status;
        self.ui_state.verifier_checking = verifier_checking;
    }

    pub async fn sync_ui_state(&mut self) {
        // Domain state is synced from ArchonState in sync_from_archon_state()
        // This method only handles UI-specific syncs
        let artifact_content = if let Some(ref art) = self.artifact_state.active {
            art.content()
        } else {
            String::new()
        };
        let artifact_language = self
            .artifact_state
            .active
            .as_ref()
            .map(|a| a.language.clone())
            .unwrap_or_default();
        let artifact_path = self
            .artifact_state
            .active
            .as_ref()
            .and_then(|a| a.path.as_ref().map(|p| p.to_string_lossy().to_string()))
            .unwrap_or_default();

        let pending_tool_call =
            self.tool_state
                .pending_tool_call
                .as_ref()
                .map(|tc| crate::ui::state::UIToolCall {
                    name: tc.name.clone(),
                    args: serde_json::to_string(&tc.arguments).unwrap_or_default(),
                });

        let tool_call_log: Vec<crate::ui::state::UIToolCallEntry> = self
            .tool_state
            .tool_call_log
            .iter()
            .map(|e| crate::ui::state::UIToolCallEntry {
                name: e.name.clone(),
                status: if e.done {
                    "done".to_string()
                } else {
                    "running".to_string()
                },
                elapsed_ms: e.elapsed.map(|d| d.as_millis() as u64),
                args: e.args.clone(),
            })
            .collect();

        let available_sessions: Vec<(String, String, String)> = self
            .session_list
            .available
            .iter()
            .map(|s| {
                (
                    s.id.clone(),
                    s.name.clone().unwrap_or_default(),
                    s.model.clone(),
                )
            })
            .collect();

        let (used, max, margin) = self
            .archon
            .registry
            .command_bus
            .session_context_usage()
            .await
            .unwrap_or((
                0,
                self.config.llm.context_length,
                self.config.llm.context_safety_margin,
            ));

        self.ui_state.connected = self.connected;
        self.ui_state.model_name = self
            .model_state
            .loaded_id
            .clone()
            .unwrap_or_else(|| self.config.llm.model.clone());
        self.ui_state.loaded_model_id = self.model_state.loaded_id.clone();
        self.ui_state.model_loaded = self.model_state.loaded_id.is_some();
        self.ui_state.session_id = self.session_id.clone();
        self.ui_state.input_buffer = self.input_pane.input_buffer.clone();
        self.ui_state.focus = format!("{:?}", self.focus);
        self.ui_state.show_terminal = self.pane_layout.show_terminal;
        self.ui_state.show_artifacts = self.pane_layout.show_artifacts;
        self.ui_state.show_tree = self.pane_layout.show_tree;
        self.ui_state.show_debug = self.pane_layout.show_debug;
        self.ui_state.show_help = self.pane_layout.show_help;
        self.ui_state.show_sessions = self.pane_layout.show_sessions;
        self.ui_state.show_config = self.pane_layout.show_config;
        self.ui_state.show_security = self.pane_layout.show_security;
        self.ui_state.debug_output = self.debug_state.output.clone();
        self.ui_state.debug_autoscroll = self.debug_state.autoscroll;
        self.ui_state.needs_redraw = self.needs_redraw;
        self.ui_state.should_quit = self.should_quit;
        self.ui_state.available_models = self.model_state.available.clone();
        self.ui_state.available_sessions = available_sessions;
        self.ui_state.artifact_content = artifact_content;
        self.ui_state.artifact_language = artifact_language;
        self.ui_state.artifact_path = artifact_path;
        self.ui_state.pending_tool_call = pending_tool_call;
        self.ui_state.pending_model_change = self.model_state.pending_change.clone();
        self.ui_state.tool_call_log = tool_call_log;
        self.ui_state.context_tokens_used = used;
        self.ui_state.context_max = max;
        self.ui_state.context_safety_margin = margin;
        self.ui_state.qdrant_healthy = self.qdrant_healthy;
        self.ui_state.show_host = self.pane_layout.show_host;
        self.ui_state.host = self.config.llm.host.clone();
        self.ui_state.port = self.config.llm.port;
        self.ui_state.reasoning_mode = self.config.llm.reasoning_mode;
        self.ui_state.executing_tool_name = self.tool_state.executing_tool_name.clone();
        self.ui_state.tool_confirm_index = self.tool_state.tool_confirm_index;
        self.ui_state.unload_confirm_index = self.model_state.unload_confirm_index;
        self.ui_state.session_cursor = self.session_list.cursor;
        self.ui_state.session_delete_mode = self.session_list.delete_mode;
        self.ui_state.session_delete_confirm = self.session_list.delete_confirm;
        self.ui_state.sessions_marked = self.session_list.marked.clone();
        self.ui_state.debug_scroll = self.debug_state.scroll;
        self.ui_state.chat_history_text = self.input_pane.get_history_text();
        self.ui_state.chat_cursor = self.input_pane.chat_cursor;
        self.ui_state.chat_scroll = self.input_pane.chat_scroll;
        self.ui_state.chat_selection = self.input_pane.chat_selection;
        // Phase 1-2: Additional UI fields
        self.ui_state.help_scroll = self.pane_layout.help_scroll;
        self.ui_state.security_cursor = self.security_cursor;
        self.ui_state.executing_tool_elapsed_ms = self
            .tool_state
            .executing_tool_since
            .map(|t| t.elapsed().as_millis() as u64);
        self.ui_state.host_input_buffer = self.host_input_buffer.clone();
        self.ui_state.config_cursor = self.config_editor.cursor;
        self.ui_state.config_scroll = self.config_editor.scroll;
        self.ui_state.config_list_page = self.config_editor.list_page;
        self.ui_state.config_focus = format!("{:?}", self.config_editor.focus);
        self.ui_state.config_editing = self.config_editor.editing;
        self.ui_state.config_button_cursor = self.config_editor.button_cursor;
        self.ui_state.config_restart_required = self.config_editor.restart_required;
        self.ui_state.session_delete_confirm_sel = self.session_list.delete_confirm_sel;
        self.ui_state.chat_auto_scroll = self.input_pane.chat_auto_scroll;
        self.ui_state.show_plan = self.pane_layout.show_plan;
        self.ui_state.show_health = self.pane_layout.show_health;
        self.ui_state.health_tab = self.health_overlay.tab_index();
        self.ui_state.health_scroll = self.health_overlay.scroll;
        self.ui_state.health_audit_tail = self.health_overlay.audit_tail.clone();
        self.ui_state.health_last_load_error = self.health_overlay.last_load_error.clone();
        eval_status::sync_latest_eval(self).await;
        // Phase 3: Simple artifact/config editor fields
        self.ui_state.artifact_title = self
            .artifact_state
            .active
            .as_ref()
            .map(|a| a.title.clone())
            .unwrap_or_default();
        self.ui_state.config_edit_field = self
            .config_editor
            .edit_field
            .map(|f| format!("{:?}", f))
            .unwrap_or_default();
        self.ui_state.config_edit_buffer = self.config_editor.edit_buffer.clone();
        self.ui_state.config_edit_cursor = self.config_editor.edit_cursor;
        self.ui_state.config_edit_scroll = self.config_editor.edit_scroll;
        // MCP server states — read from sync cache; updated by MCPClientManager on connect/disconnect
        if let Some(ref mcp) = self.mcp_manager {
            let states = mcp.get_ui_states_sync();
            self.ui_state.last_toks_per_sec = self.model_state.last_toks_per_sec;
            self.ui_state.mcp_servers = states
                .into_iter()
                .map(|(name, status, tools)| {
                    let status_str = match status {
                        crate::mcp::McpServerStatus::Disconnected => "Disconnected".to_string(),
                        crate::mcp::McpServerStatus::Connecting => "Connecting...".to_string(),
                        crate::mcp::McpServerStatus::Connected {
                            server_info,
                            tool_count,
                        } => {
                            format!("Connected: {} ({} tools)", server_info, tool_count)
                        }
                        crate::mcp::McpServerStatus::Error(e) => format!("Error: {}", e),
                    };
                    crate::ui::state::UIMcpServer {
                        name,
                        status: status_str,
                        tools,
                        error: None,
                    }
                })
                .collect();
        }
    }

    fn set_focus(&mut self, focus: Focus) {
        self.publish_event(AppEvent::UI(UIEvent::SetFocus(focus)));
    }

    async fn open_sessions_list(&mut self) {
        self.session_list.delete_mode = false;
        self.session_list.delete_confirm = false;
        self.session_list.cursor = 0;
        self.ui_set_pane_visible(crate::app_core::state::ui_chrome::PaneId::Sessions, true);
        self.ui_set_focus(Focus::Sessions);

        let current_id = self.session_id.clone();
        let _ = self
            .dispatch_command(AgentCommand::ListSessions {
                exclude_session_id: Some(current_id),
            })
            .await;
    }

    async fn load_session(&mut self, id: &str) {
        let _ = self
            .dispatch_command(AgentCommand::LoadSession {
                session_id: id.to_string(),
            })
            .await;
        self.log_msg("info", "System", &format!("Loaded session: {}", id));
    }

    async fn delete_selected_session(&mut self) {
        let to_delete: Vec<String> = if self.session_list.delete_mode {
            self.session_list
                .available
                .iter()
                .enumerate()
                .filter(|(i, _)| self.session_list.marked.get(*i).copied().unwrap_or(false))
                .map(|(_, s)| s.id.clone())
                .collect()
        } else {
            self.session_list
                .available
                .get(self.session_list.cursor)
                .map(|s| s.id.clone())
                .into_iter()
                .collect()
        };

        for id in &to_delete {
            let _ = self
                .dispatch_command(AgentCommand::DeleteSession {
                    session_id: id.clone(),
                })
                .await;
            if *id == self.session_id {
                self.publish_event(AppEvent::UI(UIEvent::ClearHistory));
                self.input_pane.chat_scroll = 0;
                self.input_pane.chat_cursor = 0;
                let _ = self
                    .dispatch_command(AgentCommand::CreateSession {
                        name: "New Session".to_string(),
                        model: self.config.llm.model.clone(),
                    })
                    .await;
                let archon = &self.archon;
                if let Ok(new_id) = archon
                    .storage()
                    .create_session("New Session", &self.config.llm.model)
                    .await
                {
                    self.session_id = new_id;
                }
            }
        }

        self.session_list.delete_confirm = false;
        self.session_list.delete_mode = false;
        let archon = &self.archon;
        match archon.storage().list_sessions().await {
            Ok(sessions) => {
                use crate::app_core::state::session_list::SessionInfo;
                let current_id = self.session_id.clone();
                let filtered: Vec<SessionInfo> = sessions
                    .into_iter()
                    .filter(|(id, _, _, _)| id != &current_id)
                    .map(|(id, model, created_at, name)| SessionInfo {
                        id,
                        name,
                        created_at,
                        model,
                    })
                    .collect();
                self.session_list.marked = vec![false; filtered.len()];
                self.session_list.available = filtered;
                if self.session_list.cursor >= self.session_list.available.len() {
                    self.session_list.cursor = self.session_list.available.len().saturating_sub(1);
                }
            }
            Err(e) => {
                self.log_msg("error", "Storage", &format!("list_sessions error: {}", e));
            }
        }
    }

    async fn handle_host_input(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char(c) => self.host_input_buffer.push(c),
            KeyCode::Backspace => {
                self.host_input_buffer.pop();
            }
            KeyCode::Enter => {
                let parts: Vec<&str> = self.host_input_buffer.split(':').collect();
                if parts.len() == 2 {
                    if let Ok(port) = parts[1].parse::<u16>() {
                        self.config.llm.host = parts[0].to_string();
                        self.config.llm.port = port;
                        let _ = self
                            .archon
                            .registry
                            .command_bus
                            .session_set_llm_host_port(parts[0].to_string(), port)
                            .await;
                        self.save_config();
                        self.refresh_models().await;
                    }
                }
                self.ui_set_focus(Focus::Input);
            }
            KeyCode::Esc => {
                self.ui_set_focus(Focus::Input);
            }
            _ => {}
        }
    }

    async fn sync_vectordb_from_config(&mut self) {
        if self.config.vectordb.enabled {
            self.vectordb = Some(VectorDb::new(
                self.config.vectordb.clone(),
                crate::llm::openai_compat::OpenAiCompatClient::new(self.config.llm.clone()),
            ));
        } else {
            self.vectordb = None;
        }
    }

    async fn handle_ctrl_k(&mut self, code: KeyCode) {
        match code {
            KeyCode::Char('c') => {
                self.publish_event(AppEvent::UI(UIEvent::ClearHistory));
                let _ = self
                    .archon
                    .registry
                    .command_bus
                    .session_set_context_summary(None)
                    .await;
                let archon = &self.archon;
                let _ = archon
                    .storage()
                    .save_session_summary(&self.session_id, "")
                    .await;
                self.artifact_state.active = None;
                self.input_pane.chat_scroll = 0;
                self.input_pane.chat_cursor = 0;
                self.input_pane.chat_selection = None;
                self.debug_state.reset();
            }
            KeyCode::Char('t') => {
                let visible = !self.pane_layout.show_terminal;
                self.config.ui.show_terminal = visible;
                self.save_config();
                self.ui_set_pane_visible(
                    crate::app_core::state::ui_chrome::PaneId::Terminal,
                    visible,
                );
            }
            KeyCode::Char('a') => {
                let visible = !self.pane_layout.show_artifacts;
                self.config.ui.show_artifacts = visible;
                self.save_config();
                self.ui_set_pane_visible(
                    crate::app_core::state::ui_chrome::PaneId::Artifacts,
                    visible,
                );
            }
            KeyCode::Char('d') => {
                let visible = !self.pane_layout.show_debug;
                self.config.ui.show_debug = visible;
                self.save_config();
                self.ui_set_pane_visible(crate::app_core::state::ui_chrome::PaneId::Debug, visible);
            }
            KeyCode::Char('b') => {
                if self.debug_state.autoscroll {
                    self.debug_state.disable_autoscroll();
                } else {
                    self.debug_state.enable_autoscroll();
                }
            }
            KeyCode::Char('f') => {
                let visible = !self.pane_layout.show_tree;
                self.config.ui.show_tree = visible;
                self.save_config();
                self.ui_set_pane_visible(crate::app_core::state::ui_chrome::PaneId::Tree, visible);
            }
            KeyCode::Char('r') => {
                self.refresh_models().await;
            }
            KeyCode::Char('l') => {
                self.open_sessions_list().await;
            }
            KeyCode::Char('s') => {
                self.open_config_view();
            }
            KeyCode::Char('h') => {
                let visible = !self.pane_layout.show_health;
                self.ui_set_pane_visible(
                    crate::app_core::state::ui_chrome::PaneId::Health,
                    visible,
                );
            }
            _ => {}
        }
    }

    pub async fn refresh_models(&mut self) {
        // Model refresh is a command (capability boundary). App is only a dispatcher.
        let _ = self.dispatch_command(AgentCommand::RefreshModels).await;

        // Check Qdrant health if configured
        if self.config.vectordb.enabled {
            if let Some(vdb) = &self.vectordb {
                self.qdrant_healthy = Some(vdb.health_check().await);
            } else {
                self.qdrant_healthy = Some(false);
            }
        } else {
            self.qdrant_healthy = None;
        }
    }

    pub fn on_message_chunk(&mut self, chunk: &str) {
        self.model_state.pending_chunk_count += 1;
        self.debug_state.append(chunk);

        if self.input_pane.chat_auto_scroll {
            self.input_pane
                .ensure_history_cache(&self.ui_state.chat_history);
            self.input_pane.chat_cursor = self.input_pane.history_char_count;
        }

        self.cap_debug_output();
    }

    pub fn on_tool_call_started(&mut self, name: &str, args: &str) {
        self.log_msg("debug", "Tool Call", &format!("{}({})", name, args));
    }

    pub fn on_tool_call_completed(
        &mut self,
        name: &str,
        args: &str,
        result: &str,
        elapsed_ms: u64,
    ) {
        self.log_msg(
            "debug",
            "Tool Output",
            &format!("[{}ms] {}", elapsed_ms, result),
        );

        let file_modifying = matches!(
            name,
            "file_write" | "search_replace" | "execute_command" | "create_directory"
        );
        if file_modifying {
            self.pane_layout.tree.refresh();
            let arguments: serde_json::Value =
                serde_json::from_str(args).unwrap_or_else(|_| serde_json::json!({}));
            let call = ToolCall {
                name: name.to_string(),
                arguments,
                id: String::new(),
            };
            self.populate_artifact_from_tool(&call);
        }
    }

    pub fn on_tool_call_failed(&mut self, name: &str, args: &str, error: &str) {
        self.log_msg(
            "error",
            "Tool Output",
            &format!("{}({}) -> {}", name, args, error),
        );
    }

    pub fn on_docs_ingest_progress(
        &mut self,
        files_done: usize,
        files_total: usize,
        current_file: &str,
    ) {
        self.docs_ingest_files_done = files_done;
        self.docs_ingest_files_total = files_total;
        self.docs_ingest_current_file = current_file.to_string();
        self.needs_redraw = true;
    }

    pub fn on_docs_ingest_completed(&mut self, result: &str) {
        self.docs_ingest_running = false;
        self.docs_ingest_status = Some(result.to_string());
        self.needs_redraw = true;
    }

    pub fn on_docs_ingest_failed(&mut self, error: &str) {
        self.docs_ingest_running = false;
        self.docs_ingest_status = Some(format!("Error: {}", error));
        self.needs_redraw = true;
    }

    // Tool execution and chat resumption are orchestrated by Archon/CommandBus.

    fn populate_artifact_from_tool(&mut self, call: &ToolCall) {
        // Extract file path from tool arguments
        let file_path = match call.name.as_str() {
            "file_write" => call.arguments.get("path").and_then(|v| v.as_str()),
            "search_replace" => call.arguments.get("path").and_then(|v| v.as_str()),
            "execute_command" => None, // command output goes to debug, not artifact
            "create_directory" => None,
            _ => None,
        };

        if let Some(path_str) = file_path {
            let path = std::path::Path::new(path_str);
            if let Ok(content) = std::fs::read_to_string(path) {
                let lang = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("text")
                    .to_string();
                let title = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(path_str)
                    .to_string();
                self.artifact_state.active = Some(Artifact::new(title, lang, &content));
                self.artifact_state.active.as_mut().unwrap().path = Some(path.to_path_buf());
                self.config.ui.show_artifacts = true;
                self.ui_set_pane_visible(
                    crate::app_core::state::ui_chrome::PaneId::Artifacts,
                    true,
                );
            }
        }
    }

    pub(super) fn open_artifact_file(&mut self, path_str: &str, title_hint: &str) {
        let mut path = std::path::PathBuf::from(path_str);
        if !path.is_absolute() {
            path = crate::evals::repo_root_dir().join(path);
        }
        let path = path;

        match std::fs::read_to_string(&path) {
            Ok(content) => {
                let lang = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("text")
                    .to_string();
                let title = if !title_hint.trim().is_empty() {
                    title_hint.to_string()
                } else {
                    path.file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or(path_str)
                        .to_string()
                };
                let mut art = Artifact::new(title, lang, &content);
                art.path = Some(path);
                self.artifact_state.active = Some(art);
                self.config.ui.show_artifacts = true;
                self.ui_set_pane_visible(
                    crate::app_core::state::ui_chrome::PaneId::Artifacts,
                    true,
                );
                self.ui_set_focus(Focus::Artifact);
            }
            Err(e) => {
                self.log_msg(
                    "error",
                    "Artifact",
                    &format!("Failed to open {}: {}", path.display(), e),
                );
            }
        }
    }

    fn save_artifact(&mut self) {
        if let Some(art) = &self.artifact_state.active {
            if let Some(path) = &art.path {
                let content = art.content();
                match std::fs::write(path, &content) {
                    Ok(_) => self.log_msg("info", "Artifact", &format!("Saved {}", path.display())),
                    Err(e) => self.log_msg("error", "Artifact", &format!("Save failed: {e}")),
                }
            } else {
                self.log_msg(
                    "info",
                    "Artifact",
                    "No file path — open a file from the tree to enable saving.",
                );
            }
        }
    }

    async fn handle_menu_input(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => {
                self.publish_event(AppEvent::UI(UIEvent::MenuClosed));
                self.ui_set_focus(Focus::Input);
            }
            KeyCode::Left => {
                self.publish_event(AppEvent::UI(UIEvent::MenuPrevMenu));
            }
            KeyCode::Right => {
                self.publish_event(AppEvent::UI(UIEvent::MenuNextMenu));
            }
            KeyCode::Down => {
                self.publish_event(AppEvent::UI(UIEvent::MenuNextItem));
            }
            KeyCode::Up => {
                self.publish_event(AppEvent::UI(UIEvent::MenuPrevItem));
            }
            KeyCode::Enter => {
                if self.menu_bar.is_open {
                    if let Some(mi) = self.menu_bar.active_menu {
                        let item = &self.menu_bar.menus[mi].items[self.menu_bar.active_item];
                        if let Some(a) = &item.action {
                            self.dispatch_action(a.clone()).await;
                        }
                    }
                    self.publish_event(AppEvent::UI(UIEvent::MenuClosed));
                    // Only reset to Input if the action didn't navigate elsewhere.
                    // dispatch_action may have set self.focus directly (e.g. DocsIngest).
                    if self.focus == Focus::Menu {
                        self.ui_set_focus(Focus::Input);
                    }
                } else {
                    self.publish_event(AppEvent::UI(UIEvent::MenuOpened));
                }
            }
            _ => {}
        }
    }

    pub async fn execute_model_change(&mut self, model_id: &str) {
        let clean_model = model_id.to_string();

        // 1. Identify what's actually loaded, ignoring the embedding model.
        let embed_model = self.config.vectordb.embedding_model.clone();
        let currently_loaded = self.model_state.loaded_id.clone();

        self.log_msg(
            "info",
            "System",
            &format!(
                "Model Change Request: Current='{:?}', Target='{}', Embed='{}'",
                currently_loaded, clean_model, embed_model
            ),
        );

        // 2. Already loaded?
        if let Some(ref loaded) = currently_loaded {
            if loaded == &clean_model {
                self.log_msg(
                    "info",
                    "System",
                    "Target model is already loaded. Skipping load.",
                );
                return;
            }
        }

        // 3. Update config/session synchronously (fast local ops).
        self.config.llm.model = clean_model.clone();
        let load_profile = self.config.llm.apply_load_profile_for_model(&clean_model);
        self.archon
            .registry
            .command_bus
            .set_llm_model(clean_model.clone());
        let _ = self
            .archon
            .registry
            .command_bus
            .session_set_llm_model(clean_model.clone())
            .await;
        let _ = self
            .archon
            .registry
            .command_bus
            .session_set_llm_context_length(self.config.llm.context_length)
            .await;
        let _ = self
            .archon
            .registry
            .command_bus
            .session_set_llm_kv_cache_offload(self.config.llm.kv_cache_offload)
            .await;
        if let Some(profile_name) = load_profile.profile_name {
            self.log_msg(
                "info",
                "System",
                &format!("Applied model load profile '{}'", profile_name),
            );
        }
        self.save_config();

        // 4. Unload old model then load new one in a background task so the TUI event
        // loop isn't blocked by the round-trip latency of the remote backend (RunPod).
        // Progress / completion surfaces via ModelLoaded / ModelLoadFailed events.
        let cb = self.archon.registry.command_bus.clone();
        let model_to_unload = currently_loaded
            .filter(|m| !crate::app_core::model_ids::is_embedding_model_id(m, &embed_model));
        let target = clean_model.clone();
        if let Some(ref old) = model_to_unload {
            self.log_msg(
                "info",
                "System",
                &format!("Unloading old chat model: {}", old),
            );
        }
        tokio::spawn(async move {
            if let Some(old) = model_to_unload {
                let _ = cb
                    .execute(AgentCommand::UnloadModel { model_id: old })
                    .await;
            }
            let _ = cb
                .execute(AgentCommand::LoadModel {
                    model_id: target,
                    context_length: None,
                })
                .await;
            let _ = cb.execute(AgentCommand::RefreshModels).await;
        });
    }

    async fn dispatch_action(&mut self, action: MenuAction) {
        match action {
            MenuAction::Quit => self.should_quit = true,
            MenuAction::ClearChat => {
                self.publish_event(AppEvent::UI(UIEvent::ClearHistory));
                self.artifact_state.active = None;
                self.input_pane.chat_scroll = 0;
                self.input_pane.chat_cursor = 0;
                self.input_pane.chat_selection = None;
                self.debug_state.output.clear();
            }
            MenuAction::OpenSessions => {
                self.open_sessions_list().await;
            }
            MenuAction::IndexCodebase => {
                self.publish_event(AppEvent::System(SystemEvent::IndexStarted));
                let archon = self.archon.clone();
                tokio::spawn(async move {
                    let _ = archon.dispatch(AgentCommand::IndexCodebase).await;
                });
            }
            MenuAction::OpenMcpServers => {
                self.ui_set_pane_visible(
                    crate::app_core::state::ui_chrome::PaneId::McpServers,
                    true,
                );
                self.ui_set_focus(Focus::McpServers);
                self.ui_set_mcp_cursor(0);
            }
            MenuAction::ConnectMcpServer(name) => {
                if let Some(ref mcp) = self.mcp_manager {
                    let mcp = mcp.clone();
                    tokio::spawn(async move {
                        let _ = mcp.connect_server(&name).await;
                    });
                }
            }
            MenuAction::DisconnectMcpServer(name) => {
                if let Some(ref mcp) = self.mcp_manager {
                    let mcp = mcp.clone();
                    tokio::spawn(async move {
                        mcp.disconnect_server(&name).await;
                    });
                }
            }
            MenuAction::OpenConfig => {
                self.open_config_view();
            }
            MenuAction::ToggleTerminal => {
                let visible = !self.pane_layout.show_terminal;
                self.config.ui.show_terminal = visible;
                self.save_config();
                self.ui_set_pane_visible(
                    crate::app_core::state::ui_chrome::PaneId::Terminal,
                    visible,
                );
            }
            MenuAction::ToggleArtifacts => {
                let visible = !self.pane_layout.show_artifacts;
                self.config.ui.show_artifacts = visible;
                self.save_config();
                self.ui_set_pane_visible(
                    crate::app_core::state::ui_chrome::PaneId::Artifacts,
                    visible,
                );
            }
            MenuAction::ToggleTree => {
                let visible = !self.pane_layout.show_tree;
                self.config.ui.show_tree = visible;
                self.save_config();
                self.ui_set_pane_visible(crate::app_core::state::ui_chrome::PaneId::Tree, visible);
            }
            MenuAction::ToggleDebug => {
                let visible = !self.pane_layout.show_debug;
                self.config.ui.show_debug = visible;
                self.save_config();
                self.ui_set_pane_visible(crate::app_core::state::ui_chrome::PaneId::Debug, visible);
            }
            MenuAction::ToggleHealth => {
                let visible = !self.pane_layout.show_health;
                self.ui_set_pane_visible(
                    crate::app_core::state::ui_chrome::PaneId::Health,
                    visible,
                );
            }
            MenuAction::ToggleHost => {
                let visible = !self.pane_layout.show_host;
                self.config.ui.show_host = visible;
                self.save_config();
                self.ui_set_pane_visible(crate::app_core::state::ui_chrome::PaneId::Host, visible);
            }
            MenuAction::ToggleReasoning => {
                self.config.llm.reasoning_mode = !self.config.llm.reasoning_mode;
                self.save_config();
                self.update_menu_state();
            }
            MenuAction::RefreshModels => {
                self.refresh_models().await;
            }
            MenuAction::EjectModel => {
                let Some(model) = self.model_state.loaded_id.clone() else {
                    self.log_msg("warn", "System", "No model is currently loaded.");
                    self.update_menu_state();
                    self.refresh_models().await;
                    return;
                };
                if crate::app_core::model_ids::is_embedding_model_id(
                    &model,
                    &self.config.vectordb.embedding_model,
                ) {
                    self.log_msg(
                        "warn",
                        "System",
                        "Refusing to eject embedding model from Model menu.",
                    );
                    self.update_menu_state();
                    self.refresh_models().await;
                    return;
                }
                self.log_msg(
                    "info",
                    "System",
                    &format!("Ejecting loaded model: {}", model),
                );
                let _ = self
                    .dispatch_command(AgentCommand::UnloadModel { model_id: model })
                    .await;
                self.update_menu_state();
                self.refresh_models().await;
            }
            MenuAction::SelectModel(m) => {
                let clean_model = m
                    .trim_start_matches("• ")
                    .trim_start_matches("  ")
                    .to_string();
                if clean_model == self.config.llm.model && !self.model_state.loaded_id.is_none() {
                    return;
                }

                // Only prompt unload if the target model is different AND something is loaded
                if let Ok(models) = self.archon.registry.llm.list_model_inventory().await {
                    match decide_model_selection(
                        &models,
                        &clean_model,
                        &self.config.vectordb.embedding_model,
                    ) {
                        ModelSelectionDecision::ActivateAlreadyLoaded => {
                            // Target model already loaded — just point the session/config at it (no extra load call)
                            self.log_msg(
                                "info",
                                "System",
                                &format!(
                                    "Switching active model to already-loaded '{}'",
                                    clean_model
                                ),
                            );
                            self.config.llm.model = clean_model.clone();
                            let load_profile =
                                self.config.llm.apply_load_profile_for_model(&clean_model);
                            let _ = self
                                .archon
                                .registry
                                .command_bus
                                .session_set_llm_model(clean_model.clone())
                                .await;
                            let _ = self
                                .archon
                                .registry
                                .command_bus
                                .session_set_llm_context_length(self.config.llm.context_length)
                                .await;
                            let _ = self
                                .archon
                                .registry
                                .command_bus
                                .session_set_llm_kv_cache_offload(self.config.llm.kv_cache_offload)
                                .await;
                            if let Some(profile_name) = load_profile.profile_name {
                                self.log_msg(
                                    "info",
                                    "System",
                                    &format!("Applied model load profile '{}'", profile_name),
                                );
                            }
                            self.save_config();
                            self.refresh_models().await;
                        }
                        ModelSelectionDecision::PromptUnloadAndLoad => {
                            // Something else is loaded — warn before switching
                            self.publish_event(AppEvent::UI(UIEvent::ModelPromptPresented(
                                clean_model,
                            )));
                            self.publish_event(AppEvent::UI(UIEvent::ModelPromptIndexSet(0)));
                        }
                        ModelSelectionDecision::LoadDirect => {
                            self.execute_model_change(&clean_model).await;
                        }
                    }
                } else {
                    self.execute_model_change(&clean_model).await;
                }
            }
            MenuAction::SelectTheme(name) => {
                if let Ok(theme) = Theme::load_from_dir(&self.theme_manager.themes_dir, &name) {
                    self.theme_manager.active_theme = theme;
                    self.config.ui.theme = name;
                    self.save_config();
                    self.update_menu_state();
                }
            }
            MenuAction::ToggleSecurityConfirmation => {
                self.config.security.require_confirmation =
                    !self.config.security.require_confirmation;
                self.save_config();
            }
            MenuAction::ToggleSecurityCwd => {
                self.config.security.restrict_to_cwd = !self.config.security.restrict_to_cwd;
                self.save_config();
            }
            MenuAction::ToggleUnsafeSelfModEdits => {
                let enabled = !self.ui_state.unsafe_selfmod_enabled;
                let _ = self
                    .dispatch_command(AgentCommand::SetUnsafeSelfMod { enabled })
                    .await;
            }
            MenuAction::ConfigureHost => {
                self.ui_set_focus(Focus::HostInput);
            }
            MenuAction::OpenSecuritySettings => {
                self.ui_set_pane_visible(crate::app_core::state::ui_chrome::PaneId::Security, true);
                self.ui_set_focus(Focus::Security);
            }
            MenuAction::DocsIngestHtml => {
                self.open_docs_ingest_overlay();
            }
            MenuAction::Help => {
                self.ui_set_pane_visible(crate::app_core::state::ui_chrome::PaneId::Help, true);
            }
            MenuAction::ExportSession => match self.export_session_to_markdown() {
                Ok(path) => self.log_msg(
                    "info",
                    "Export",
                    &format!("Session exported to {}", path.display()),
                ),
                Err(e) => self.log_msg(
                    "error",
                    "Export",
                    &format!("Failed to export session: {}", e),
                ),
            },
        }
        self.publish_event(AppEvent::UI(UIEvent::MenuClosed));
        if self.focus == Focus::Menu {
            self.ui_set_focus(Focus::Input);
        }
    }
}
#[cfg(test)]
#[path = "app_tests/mod.rs"]
mod tests;

fn should_apply_archon_input_buffer(
    last_archon_input_buffer: &str,
    local_input_buffer: &str,
    archon_input_buffer: &str,
    archon_session_changed: bool,
) -> bool {
    archon_session_changed
        || (archon_input_buffer != last_archon_input_buffer
            && archon_input_buffer != local_input_buffer)
}

fn format_elapsed(d: std::time::Duration) -> String {
    let ms = d.as_millis();
    if ms < 1000 {
        format!(" {}ms", ms)
    } else {
        format!(" {:.3}s", d.as_secs_f64())
    }
}
fn insert_char(s: &mut String, char_idx: usize, c: char) {
    let byte_idx = s
        .char_indices()
        .nth(char_idx)
        .map(|(i, _)| i)
        .unwrap_or_else(|| s.len());
    s.insert(byte_idx, c);
}
fn remove_char(s: &mut String, char_idx: usize) {
    let start = s
        .char_indices()
        .nth(char_idx)
        .map(|(i, _)| i)
        .unwrap_or_else(|| s.len());
    let end = s
        .char_indices()
        .nth(char_idx + 1)
        .map(|(i, _)| i)
        .unwrap_or_else(|| s.len());
    if start < end && end <= s.len() {
        s.replace_range(start..end, "");
    }
}
