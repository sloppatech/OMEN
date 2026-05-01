use crate::app::App;
use crate::app_core::state::config_editor::{
    ConfigFieldId, ConfigFocus, ConfigItemKind, ConfigPicker,
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

mod actions;
mod items;
mod rendering;

impl App {
    pub(crate) fn open_config_view(&mut self) {
        self.ui_set_pane_visible(crate::app_core::state::ui_chrome::PaneId::Config, true);
        self.ui_set_focus(crate::app_core::state::focus::Focus::Config);
        self.publish_event(crate::app_core::events::AppEvent::UI(
            crate::app_core::events::UIEvent::MenuClosed,
        ));
        self.config_editor.cursor = 0;
        self.config_editor.scroll = 0;
        self.config_editor.editing = false;
        self.config_editor.edit_buffer.clear();
        self.config_editor.edit_cursor = 0;
        self.config_editor.edit_scroll = 0;
        self.config_editor.edit_field = None;
        self.config_editor.picker = None;
        self.config_editor.focus = ConfigFocus::List;
        self.config_editor.button_cursor = 0;
        self.config_editor.original = Some(self.config.clone());
        self.config_editor.baseline_storage = self.config.storage.clone();
        self.config_editor.restart_required = false;
    }

    pub(crate) fn close_config_view(&mut self) {
        self.ui_set_pane_visible(crate::app_core::state::ui_chrome::PaneId::Config, false);
        self.ui_set_focus(crate::app_core::state::focus::Focus::Input);
        self.config_editor.editing = false;
        self.config_editor.edit_buffer.clear();
        self.config_editor.edit_cursor = 0;
        self.config_editor.edit_scroll = 0;
        self.config_editor.edit_field = None;
        self.config_editor.picker = None;
        self.config_editor.focus = ConfigFocus::List;
        self.config_editor.button_cursor = 0;
        self.config_editor.original = None;
    }

    pub(crate) async fn toggle_bool_field(&mut self, field: ConfigFieldId) {
        match field {
            ConfigFieldId::LlmReasoning => {
                self.config.llm.reasoning_mode = !self.config.llm.reasoning_mode;
                let _ = self
                    .archon
                    .registry
                    .command_bus
                    .session_set_llm_reasoning_mode(self.config.llm.reasoning_mode)
                    .await;
                self.update_menu_state();
            }
            ConfigFieldId::LlmContextSummarize => {
                self.config.llm.context_summarize = !self.config.llm.context_summarize;
                let _ = self
                    .archon
                    .registry
                    .command_bus
                    .session_set_llm_context_summarize(self.config.llm.context_summarize)
                    .await;
            }
            ConfigFieldId::LlmKvCacheOffload => {
                self.config.llm.kv_cache_offload = !self.config.llm.kv_cache_offload;
                let _ = self
                    .archon
                    .registry
                    .command_bus
                    .session_set_llm_kv_cache_offload(self.config.llm.kv_cache_offload)
                    .await;
            }
            ConfigFieldId::UiShowTree => {
                self.config.ui.show_tree = !self.config.ui.show_tree;
                self.ui_set_pane_visible(
                    crate::app_core::state::ui_chrome::PaneId::Tree,
                    self.config.ui.show_tree,
                );
            }
            ConfigFieldId::UiShowArtifacts => {
                self.config.ui.show_artifacts = !self.config.ui.show_artifacts;
                self.ui_set_pane_visible(
                    crate::app_core::state::ui_chrome::PaneId::Artifacts,
                    self.config.ui.show_artifacts,
                );
            }
            ConfigFieldId::UiShowTerminal => {
                self.config.ui.show_terminal = !self.config.ui.show_terminal;
                self.ui_set_pane_visible(
                    crate::app_core::state::ui_chrome::PaneId::Terminal,
                    self.config.ui.show_terminal,
                );
            }
            ConfigFieldId::UiShowDebug => {
                self.config.ui.show_debug = !self.config.ui.show_debug;
                self.ui_set_pane_visible(
                    crate::app_core::state::ui_chrome::PaneId::Debug,
                    self.config.ui.show_debug,
                );
            }
            ConfigFieldId::UiShowHost => {
                self.config.ui.show_host = !self.config.ui.show_host;
                self.ui_set_pane_visible(
                    crate::app_core::state::ui_chrome::PaneId::Host,
                    self.config.ui.show_host,
                );
            }
            ConfigFieldId::SecurityRequireConfirm => {
                self.config.security.require_confirmation =
                    !self.config.security.require_confirmation;
            }
            ConfigFieldId::SecurityRestrictCwd => {
                self.config.security.restrict_to_cwd = !self.config.security.restrict_to_cwd;
            }
            ConfigFieldId::VectorEnabled => {
                self.config.vectordb.enabled = !self.config.vectordb.enabled;
                self.sync_vectordb_from_config().await;
            }
            ConfigFieldId::DocsEmbedToVectorDb => {
                self.config.docs.embed_to_vectordb = !self.config.docs.embed_to_vectordb;
            }
            ConfigFieldId::WebEnabled => {
                self.config.web.enabled = !self.config.web.enabled;
            }
            _ => {}
        }
    }

    pub(crate) fn recompute_restart_required(&mut self) {
        self.config_editor.restart_required =
            self.config.storage != self.config_editor.baseline_storage;
    }

    /// Cycle llm.provider: lmstudio → vllm → hosted → lmstudio, and apply live.
    pub(crate) async fn cycle_llm_provider(&mut self) {
        use crate::config::LlmProviderType;
        self.config.llm.provider = match self.config.llm.provider {
            LlmProviderType::LmStudio => LlmProviderType::Vllm,
            LlmProviderType::Vllm => LlmProviderType::Hosted,
            LlmProviderType::Hosted => LlmProviderType::LmStudio,
        };
        let _ = self
            .archon
            .registry
            .command_bus
            .session_set_llm_provider(self.config.llm.provider.clone())
            .await;
    }

    pub(crate) fn begin_edit(&mut self, field: ConfigFieldId) {
        self.config_editor.editing = true;
        self.config_editor.edit_field = Some(field);
        self.config_editor.edit_buffer = match field {
            ConfigFieldId::LlmModel => self.config.llm.model.clone(),
            ConfigFieldId::LlmHost => self.config.llm.host.clone(),
            ConfigFieldId::LlmPort => self.config.llm.port.to_string(),
            ConfigFieldId::LlmTemperature => self.config.llm.temperature.to_string(),
            ConfigFieldId::LlmContextLength => self.config.llm.context_length.to_string(),
            ConfigFieldId::LlmContextMargin => self.config.llm.context_safety_margin.to_string(),
            ConfigFieldId::LlmContextKeepLast => {
                self.config.llm.context_keep_last_messages.to_string()
            }

            ConfigFieldId::StorageSqlitePath => {
                self.config.storage.sqlite.path.clone().unwrap_or_default()
            }
            ConfigFieldId::StoragePostgresUrl => {
                self.config.storage.postgres.url.clone().unwrap_or_default()
            }
            ConfigFieldId::StoragePostgresSchema => self.config.storage.postgres.schema.clone(),
            ConfigFieldId::StoragePostgresTimeout => {
                self.config.storage.postgres.connect_timeout_ms.to_string()
            }

            ConfigFieldId::UiTheme => self.config.ui.theme.clone(),
            ConfigFieldId::UiLogLevel => self.config.ui.log_level.clone(),

            ConfigFieldId::SecurityAllowedCommands => {
                self.config.security.allowed_commands.join("\n")
            }

            ConfigFieldId::VectorQdrantUrl => self.config.vectordb.qdrant_url.clone(),
            ConfigFieldId::VectorCollection => self.config.vectordb.collection.clone(),
            ConfigFieldId::VectorEmbeddingModel => self.config.vectordb.embedding_model.clone(),
            ConfigFieldId::VectorEmbeddingContextLength => {
                self.config.vectordb.embedding_context_length.to_string()
            }
            ConfigFieldId::VectorTopK => self.config.vectordb.top_k.to_string(),
            ConfigFieldId::VectorQueryTimeout => self.config.vectordb.query_timeout_ms.to_string(),

            ConfigFieldId::WebSearxngUrl => self.config.web.searxng_url.clone(),
            ConfigFieldId::WebTimeout => self.config.web.timeout_ms.to_string(),
            ConfigFieldId::WebMinInterval => self.config.web.min_interval_ms.to_string(),
            ConfigFieldId::WebCacheTtl => self.config.web.cache_ttl_ms.to_string(),
            ConfigFieldId::WebMaxResults => self.config.web.max_results.to_string(),
            ConfigFieldId::WebLanguage => self.config.web.language.clone().unwrap_or_default(),

            ConfigFieldId::DocsVectorCollection => self.config.docs.vectordb_collection.clone(),
            ConfigFieldId::DocsVectorTopK => self.config.docs.vectordb_top_k.to_string(),
            ConfigFieldId::DocsChunkChars => self.config.docs.chunk_chars.to_string(),
            ConfigFieldId::DocsMinEmbedLength => self.config.docs.min_embed_length.to_string(),

            ConfigFieldId::AuxHostHost(i) => self
                .config
                .llm
                .aux_hosts
                .get(i)
                .map(|h| h.host.clone())
                .unwrap_or_default(),
            ConfigFieldId::AuxHostPort(i) => self
                .config
                .llm
                .aux_hosts
                .get(i)
                .map(|h| h.port.to_string())
                .unwrap_or_default(),
            ConfigFieldId::AuxHostModel(i) => self
                .config
                .llm
                .aux_hosts
                .get(i)
                .map(|h| h.model.clone())
                .unwrap_or_default(),
            ConfigFieldId::AuxHostLabel(i) => self
                .config
                .llm
                .aux_hosts
                .get(i)
                .and_then(|h| h.label.clone())
                .unwrap_or_default(),

            _ => String::new(),
        };
        self.config_editor.edit_cursor = self.config_editor.edit_buffer.chars().count();
        self.config_editor.edit_scroll = 0;
        self.config_editor.focus = ConfigFocus::Editor;
    }

    pub(crate) async fn commit_edit(&mut self, field: ConfigFieldId) {
        let v = self.config_editor.edit_buffer.trim().to_string();
        match field {
            ConfigFieldId::LlmModel => {
                self.config.llm.model = v.clone();
                let _ = self
                    .archon
                    .registry
                    .command_bus
                    .session_set_llm_model(v)
                    .await;
            }
            ConfigFieldId::LlmHost => {
                self.config.llm.host = v.clone();
                let _ = self
                    .archon
                    .registry
                    .command_bus
                    .session_set_llm_host_port(v, self.config.llm.port)
                    .await;
                self.host_input_buffer =
                    format!("{}:{}", self.config.llm.host, self.config.llm.port);
            }
            ConfigFieldId::LlmPort => {
                if let Ok(p) = v.parse::<u16>() {
                    self.config.llm.port = p;
                    let _ = self
                        .archon
                        .registry
                        .command_bus
                        .session_set_llm_host_port(self.config.llm.host.clone(), p)
                        .await;
                    self.host_input_buffer =
                        format!("{}:{}", self.config.llm.host, self.config.llm.port);
                }
            }
            ConfigFieldId::LlmTemperature => {
                if let Ok(t) = v.parse::<f32>() {
                    self.config.llm.temperature = t;
                    let _ = self
                        .archon
                        .registry
                        .command_bus
                        .session_set_llm_temperature(t)
                        .await;
                }
            }
            ConfigFieldId::LlmContextLength => {
                if let Ok(n) = v.parse::<usize>() {
                    self.config.llm.context_length = n.max(512);
                    let _ = self
                        .archon
                        .registry
                        .command_bus
                        .session_set_llm_context_length(self.config.llm.context_length)
                        .await;
                }
            }
            ConfigFieldId::LlmContextMargin => {
                if let Ok(n) = v.parse::<usize>() {
                    self.config.llm.context_safety_margin = n.min(4096);
                    let _ = self
                        .archon
                        .registry
                        .command_bus
                        .session_set_llm_context_safety_margin(
                            self.config.llm.context_safety_margin,
                        )
                        .await;
                }
            }
            ConfigFieldId::LlmContextKeepLast => {
                if let Ok(n) = v.parse::<usize>() {
                    self.config.llm.context_keep_last_messages = n.min(50);
                    let _ = self
                        .archon
                        .registry
                        .command_bus
                        .session_set_llm_context_keep_last_messages(
                            self.config.llm.context_keep_last_messages,
                        )
                        .await;
                }
            }
            ConfigFieldId::StorageSqlitePath => {
                self.config.storage.sqlite.path = if v.is_empty() { None } else { Some(v) };
                self.recompute_restart_required();
            }
            ConfigFieldId::StoragePostgresUrl => {
                self.config.storage.postgres.url = if v.is_empty() { None } else { Some(v) };
                self.recompute_restart_required();
            }
            ConfigFieldId::StoragePostgresSchema => {
                if !v.is_empty() {
                    self.config.storage.postgres.schema = v;
                    self.recompute_restart_required();
                }
            }
            ConfigFieldId::StoragePostgresTimeout => {
                if let Ok(ms) = v.parse::<u64>() {
                    self.config.storage.postgres.connect_timeout_ms = ms;
                    self.recompute_restart_required();
                }
            }
            ConfigFieldId::UiTheme => {
                if !v.is_empty() {
                    self.config.ui.theme = v.clone();
                    self.refresh_themes();
                    self.update_menu_state();
                }
            }
            ConfigFieldId::UiLogLevel => {
                if !v.is_empty() {
                    self.config.ui.log_level = v;
                }
            }
            ConfigFieldId::SecurityAllowedCommands => {
                self.config.security.allowed_commands = v
                    .lines()
                    .map(|l| l.trim())
                    .filter(|l| !l.is_empty())
                    .map(|l| l.to_string())
                    .collect();
            }
            ConfigFieldId::VectorQdrantUrl => {
                if !v.is_empty() {
                    self.config.vectordb.qdrant_url = v;
                }
            }
            ConfigFieldId::VectorCollection => {
                if !v.is_empty() {
                    self.config.vectordb.collection = v;
                }
            }
            ConfigFieldId::VectorEmbeddingModel => {
                if !v.is_empty() {
                    self.config.vectordb.embedding_model = v;
                }
            }
            ConfigFieldId::VectorEmbeddingContextLength => {
                if let Ok(n) = v.parse::<usize>() {
                    self.config.vectordb.embedding_context_length = n.max(64);
                }
            }
            ConfigFieldId::VectorTopK => {
                if let Ok(k) = v.parse::<usize>() {
                    self.config.vectordb.top_k = k.max(1).min(25);
                }
            }
            ConfigFieldId::VectorQueryTimeout => {
                if let Ok(ms) = v.parse::<u64>() {
                    self.config.vectordb.query_timeout_ms = ms;
                }
            }
            ConfigFieldId::WebSearxngUrl => {
                if !v.is_empty() {
                    self.config.web.searxng_url = v;
                }
            }
            ConfigFieldId::WebTimeout => {
                if let Ok(ms) = v.parse::<u64>() {
                    self.config.web.timeout_ms = ms;
                }
            }
            ConfigFieldId::WebMinInterval => {
                if let Ok(ms) = v.parse::<u64>() {
                    self.config.web.min_interval_ms = ms;
                }
            }
            ConfigFieldId::WebCacheTtl => {
                if let Ok(ms) = v.parse::<u64>() {
                    self.config.web.cache_ttl_ms = ms;
                }
            }
            ConfigFieldId::WebMaxResults => {
                if let Ok(m) = v.parse::<usize>() {
                    self.config.web.max_results = m.max(1).min(25);
                }
            }
            ConfigFieldId::WebLanguage => {
                self.config.web.language = if v.is_empty() { None } else { Some(v) };
            }
            ConfigFieldId::DocsVectorCollection => {
                if !v.is_empty() {
                    self.config.docs.vectordb_collection = v;
                }
            }
            ConfigFieldId::DocsVectorTopK => {
                if let Ok(k) = v.parse::<usize>() {
                    self.config.docs.vectordb_top_k = k.max(1).min(25);
                }
            }
            ConfigFieldId::DocsChunkChars => {
                if let Ok(n) = v.parse::<usize>() {
                    self.config.docs.chunk_chars = n.max(200).min(10_000);
                }
            }
            ConfigFieldId::DocsMinEmbedLength => {
                if let Ok(n) = v.parse::<usize>() {
                    self.config.docs.min_embed_length = n.min(20_000);
                }
            }
            ConfigFieldId::AuxHostHost(i) => {
                if let Some(h) = self.config.llm.aux_hosts.get_mut(i) {
                    h.host = v;
                }
            }
            ConfigFieldId::AuxHostPort(i) => {
                if let (Some(h), Ok(p)) = (self.config.llm.aux_hosts.get_mut(i), v.parse::<u16>()) {
                    h.port = p;
                }
            }
            ConfigFieldId::AuxHostModel(i) => {
                if let Some(h) = self.config.llm.aux_hosts.get_mut(i) {
                    h.model = v;
                }
            }
            ConfigFieldId::AuxHostLabel(i) => {
                if let Some(h) = self.config.llm.aux_hosts.get_mut(i) {
                    h.label = if v.is_empty() { None } else { Some(v) };
                }
            }
            _ => {}
        }
    }

    pub(crate) fn config_is_multiline(field: ConfigFieldId) -> bool {
        matches!(field, ConfigFieldId::SecurityAllowedCommands)
    }

    pub(crate) fn open_picker(&mut self, field: ConfigFieldId) {
        let (title, options) = match field {
            ConfigFieldId::UiTheme => ("Select Theme", self.list_theme_names()),
            ConfigFieldId::LlmModel => ("Select Model", self.model_state.available.clone()),
            ConfigFieldId::UiLogLevel => (
                "Select Log Level",
                vec!["error".into(), "warn".into(), "info".into(), "debug".into()],
            ),
            _ => return,
        };
        if options.is_empty() {
            self.log_msg("warn", "Config", "No options available for picker.");
            return;
        }

        let current = match field {
            ConfigFieldId::UiTheme => self.config.ui.theme.clone(),
            ConfigFieldId::LlmModel => self.config.llm.model.clone(),
            ConfigFieldId::UiLogLevel => self.config.ui.log_level.clone(),
            _ => String::new(),
        };

        let cursor = options
            .iter()
            .position(|o| o == &current)
            .unwrap_or(0)
            .min(options.len().saturating_sub(1));

        self.config_editor.picker = Some(ConfigPicker {
            title: title.into(),
            field,
            options,
            cursor,
            scroll: 0,
        });
        self.config_editor.focus = ConfigFocus::Editor;
    }

    pub(crate) fn list_theme_names(&self) -> Vec<String> {
        let mut themes = Vec::new();
        if let Ok(entries) = std::fs::read_dir(&self.theme_manager.themes_dir) {
            for entry in entries.filter_map(|e| e.ok()) {
                if entry.path().extension().and_then(|s| s.to_str()) == Some("toml") {
                    if let Some(stem) = entry.path().file_stem().and_then(|s| s.to_str()) {
                        themes.push(stem.to_string());
                    }
                }
            }
        }
        themes.sort();
        themes.dedup();
        themes
    }

    pub(crate) async fn handle_config_input(&mut self, key: KeyEvent) {
        if let Some(mut picker) = self.config_editor.picker.take() {
            let nav = match key.code {
                KeyCode::Esc => {
                    self.config_editor.picker = None;
                    self.config_editor.focus = ConfigFocus::List;
                    return;
                }
                KeyCode::Up => Some(crate::app_core::input::PickerNav::Up),
                KeyCode::Down => Some(crate::app_core::input::PickerNav::Down),
                KeyCode::PageUp => Some(crate::app_core::input::PickerNav::PageUp),
                KeyCode::PageDown => Some(crate::app_core::input::PickerNav::PageDown),
                KeyCode::Enter => {
                    let selected = picker
                        .options
                        .get(picker.cursor)
                        .cloned()
                        .unwrap_or_default();
                    match picker.field {
                        ConfigFieldId::UiTheme => {
                            self.config.ui.theme = selected;
                            self.refresh_themes();
                            self.update_menu_state();
                        }
                        ConfigFieldId::LlmModel => {
                            self.config.llm.model = selected;
                        }
                        ConfigFieldId::UiLogLevel => {
                            self.config.ui.log_level = selected;
                        }
                        _ => {}
                    }
                    self.config_editor.picker = None;
                    self.config_editor.focus = ConfigFocus::List;
                    return;
                }
                _ => None,
            };
            if let Some(nav) = nav {
                let (cursor, scroll) = crate::app_core::input::update_picker_from_nav(
                    picker.cursor,
                    picker.scroll as usize,
                    nav,
                    picker.options.len(),
                );
                picker.cursor = cursor;
                picker.scroll = scroll as u16;
            }
            self.config_editor.picker = Some(picker);
            return;
        }

        // Edit mode
        if self.config_editor.editing {
            match key.code {
                KeyCode::Esc => {
                    self.config_editor.editing = false;
                    self.config_editor.edit_field = None;
                    self.config_editor.edit_buffer.clear();
                    self.config_editor.focus = ConfigFocus::List;
                }
                KeyCode::Enter => {
                    let Some(field) = self.config_editor.edit_field else {
                        self.config_editor.editing = false;
                        return;
                    };
                    self.commit_edit(field).await;
                    self.config_editor.editing = false;
                    self.config_editor.edit_field = None;
                    self.config_editor.focus = ConfigFocus::List;
                    self.recompute_restart_required();
                }
                KeyCode::Backspace => {
                    self.config_editor.edit_buffer.pop();
                }
                KeyCode::Char(c) => {
                    if c.is_control() {
                        return;
                    }
                    self.config_editor.edit_buffer.push(c);
                }
                _ => {}
            }
            return;
        }

        // Navigation / focus switching
        // Plain Tab cycles List ↔ Buttons.
        if key.code == KeyCode::Tab && !key.modifiers.contains(KeyModifiers::CONTROL) {
            self.config_editor.focus = if self.config_editor.focus == ConfigFocus::Buttons {
                ConfigFocus::List
            } else {
                ConfigFocus::Buttons
            };
            return;
        }

        if key.modifiers.contains(KeyModifiers::CONTROL) {
            match key.code {
                KeyCode::Char('l') => self.config_editor.focus = ConfigFocus::List,
                KeyCode::Char('e') => self.config_editor.focus = ConfigFocus::Editor,
                KeyCode::Char('b') => self.config_editor.focus = ConfigFocus::Buttons,
                // Ctrl+Tab / Ctrl+Down / Ctrl+Right: forward through sections
                KeyCode::Tab | KeyCode::Down | KeyCode::Right => {
                    self.config_editor.focus = if self.config_editor.focus == ConfigFocus::Buttons {
                        ConfigFocus::List
                    } else {
                        ConfigFocus::Buttons
                    };
                }
                // Ctrl+Up / Ctrl+Left: backward (same two-way cycle)
                KeyCode::Up | KeyCode::Left => {
                    self.config_editor.focus = if self.config_editor.focus == ConfigFocus::List {
                        ConfigFocus::Buttons
                    } else {
                        ConfigFocus::List
                    };
                }
                _ => {}
            }
            return;
        }

        if self.config_editor.focus == ConfigFocus::Buttons {
            match key.code {
                KeyCode::Left => {
                    self.config_editor.button_cursor =
                        self.config_editor.button_cursor.saturating_sub(1)
                }
                KeyCode::Right => {
                    self.config_editor.button_cursor = (self.config_editor.button_cursor + 1).min(2)
                }
                KeyCode::Enter => match self.config_editor.button_cursor {
                    0 => self.save_all_config_changes().await,
                    1 => self.discard_config_changes().await,
                    _ => self.close_config_view(),
                },
                _ => {}
            }
            return;
        }

        let items = self.config_items();
        match key.code {
            KeyCode::Esc => self.close_config_view(),
            KeyCode::Up => {
                self.config_editor.cursor = self.config_editor.cursor.saturating_sub(1);
                while self.config_editor.cursor > 0
                    && matches!(
                        items[self.config_editor.cursor].kind,
                        ConfigItemKind::Header
                    )
                {
                    self.config_editor.cursor = self.config_editor.cursor.saturating_sub(1);
                }
            }
            KeyCode::Down => {
                let mut cur = self.config_editor.cursor;
                while cur + 1 < items.len() {
                    cur += 1;
                    if !matches!(items[cur].kind, ConfigItemKind::Header) {
                        break;
                    }
                }
                if !matches!(items[cur].kind, ConfigItemKind::Header) {
                    self.config_editor.cursor = cur;
                }
            }
            KeyCode::PageUp => {
                self.config_editor.cursor = self
                    .config_editor
                    .cursor
                    .saturating_sub(self.config_editor.list_page)
            }
            KeyCode::PageDown => {
                self.config_editor.cursor = (self.config_editor.cursor
                    + self.config_editor.list_page)
                    .min(items.len().saturating_sub(1))
            }
            KeyCode::Left | KeyCode::Right => {
                if let ConfigItemKind::Field(field) = items[self.config_editor.cursor].kind {
                    if field == ConfigFieldId::StorageBackend {
                        self.config.storage.backend = match self.config.storage.backend {
                            crate::config::StorageBackend::Sqlite => {
                                crate::config::StorageBackend::Postgres
                            }
                            crate::config::StorageBackend::Postgres => {
                                crate::config::StorageBackend::Sqlite
                            }
                        };
                        self.recompute_restart_required();
                    } else if field == ConfigFieldId::LlmProvider {
                        self.cycle_llm_provider().await;
                    }
                }
            }
            KeyCode::Char(' ') => {
                if let ConfigItemKind::Field(field) = items[self.config_editor.cursor].kind {
                    self.toggle_bool_field(field).await;
                }
            }
            KeyCode::Enter => match items[self.config_editor.cursor].kind {
                ConfigItemKind::Header => {}
                ConfigItemKind::Field(field) => match field {
                    ConfigFieldId::LlmReasoning
                    | ConfigFieldId::LlmContextSummarize
                    | ConfigFieldId::LlmKvCacheOffload
                    | ConfigFieldId::UiShowTree
                    | ConfigFieldId::UiShowArtifacts
                    | ConfigFieldId::UiShowTerminal
                    | ConfigFieldId::UiShowDebug
                    | ConfigFieldId::UiShowHost
                    | ConfigFieldId::SecurityRequireConfirm
                    | ConfigFieldId::SecurityRestrictCwd
                    | ConfigFieldId::VectorEnabled
                    | ConfigFieldId::DocsEmbedToVectorDb
                    | ConfigFieldId::WebEnabled => {
                        self.toggle_bool_field(field).await;
                    }
                    ConfigFieldId::AuxHostAdd => {
                        self.config.llm.aux_hosts.push(crate::config::AuxHost {
                            host: "localhost".into(),
                            port: 1234,
                            model: String::new(),
                            label: None,
                        });
                    }
                    ConfigFieldId::AuxHostRemove(i) => {
                        if i < self.config.llm.aux_hosts.len() {
                            self.config.llm.aux_hosts.remove(i);
                            self.config_editor.cursor = self.config_editor.cursor.saturating_sub(1);
                        }
                    }
                    ConfigFieldId::StorageBackend => {
                        self.config.storage.backend = match self.config.storage.backend {
                            crate::config::StorageBackend::Sqlite => {
                                crate::config::StorageBackend::Postgres
                            }
                            crate::config::StorageBackend::Postgres => {
                                crate::config::StorageBackend::Sqlite
                            }
                        };
                        self.recompute_restart_required();
                    }
                    ConfigFieldId::LlmProvider => {
                        self.cycle_llm_provider().await;
                    }
                    ConfigFieldId::UiTheme
                    | ConfigFieldId::LlmModel
                    | ConfigFieldId::UiLogLevel => self.open_picker(field),
                    _ => self.begin_edit(field),
                },
            },
            _ => {}
        }
    }
}
