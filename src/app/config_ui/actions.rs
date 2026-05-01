use crate::app::App;
use crate::app_core::state::config_editor::ConfigFocus;

impl App {
    pub(super) async fn apply_config_to_runtime(&mut self) {
        self.ui_set_pane_visible(
            crate::app_core::state::ui_chrome::PaneId::Tree,
            self.config.ui.show_tree,
        );
        self.ui_set_pane_visible(
            crate::app_core::state::ui_chrome::PaneId::Artifacts,
            self.config.ui.show_artifacts,
        );
        self.ui_set_pane_visible(
            crate::app_core::state::ui_chrome::PaneId::Terminal,
            self.config.ui.show_terminal,
        );
        self.ui_set_pane_visible(
            crate::app_core::state::ui_chrome::PaneId::Debug,
            self.config.ui.show_debug,
        );
        self.ui_set_pane_visible(
            crate::app_core::state::ui_chrome::PaneId::Host,
            self.config.ui.show_host,
        );

        let _ = self
            .archon
            .registry
            .command_bus
            .session_set_llm_model(self.config.llm.model.clone())
            .await;
        let _ = self
            .archon
            .registry
            .command_bus
            .session_set_llm_host_port(self.config.llm.host.clone(), self.config.llm.port)
            .await;
        let _ = self
            .archon
            .registry
            .command_bus
            .session_set_llm_temperature(self.config.llm.temperature)
            .await;
        let _ = self
            .archon
            .registry
            .command_bus
            .session_set_llm_reasoning_mode(self.config.llm.reasoning_mode)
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
            .session_set_llm_context_safety_margin(self.config.llm.context_safety_margin)
            .await;
        let _ = self
            .archon
            .registry
            .command_bus
            .session_set_llm_context_keep_last_messages(self.config.llm.context_keep_last_messages)
            .await;
        let _ = self
            .archon
            .registry
            .command_bus
            .session_set_llm_context_summarize(self.config.llm.context_summarize)
            .await;
        let _ = self
            .archon
            .registry
            .command_bus
            .session_set_llm_kv_cache_offload(self.config.llm.kv_cache_offload)
            .await;
        self.host_input_buffer = format!("{}:{}", self.config.llm.host, self.config.llm.port);

        if let Ok(theme) = crate::ui::theme::Theme::load_from_dir(
            &self.theme_manager.themes_dir,
            &self.config.ui.theme,
        ) {
            self.theme_manager.active_theme = theme;
        } else {
            self.theme_manager.active_theme = crate::ui::theme::Theme::corporate_amber();
        }
        self.update_menu_state();
        self.refresh_themes();

        self.sync_vectordb_from_config().await;

        self.recompute_restart_required();
    }

    pub(super) async fn save_all_config_changes(&mut self) {
        self.apply_config_to_runtime().await;

        if let Err(e) = self.config.save_to(&self.config_path) {
            self.log_msg("error", "Config", &format!("Save failed: {}", e));
            return;
        }

        self.log_msg("info", "Config", "Saved.");
        self.config_editor.baseline_storage = self.config.storage.clone();
        self.config_editor.original = Some(self.config.clone());
        self.config_editor.restart_required = false;
        self.publish_event(crate::app_core::events::AppEvent::System(
            crate::app_core::events::SystemEvent::ConfigChanged(self.config.clone()),
        ));
    }

    pub(super) async fn discard_config_changes(&mut self) {
        let Some(original) = self.config_editor.original.clone() else {
            self.log_msg("warn", "Config", "No config snapshot to discard.");
            return;
        };

        self.config = original;
        self.config_editor.editing = false;
        self.config_editor.edit_buffer.clear();
        self.config_editor.edit_cursor = 0;
        self.config_editor.edit_scroll = 0;
        self.config_editor.edit_field = None;
        self.config_editor.picker = None;
        self.config_editor.focus = ConfigFocus::List;
        self.config_editor.baseline_storage = self.config.storage.clone();
        self.config_editor.original = Some(self.config.clone());

        self.apply_config_to_runtime().await;
        self.config_editor.restart_required = false;
        self.log_msg("info", "Config", "Discarded changes.");
        self.publish_event(crate::app_core::events::AppEvent::System(
            crate::app_core::events::SystemEvent::ConfigChanged(self.config.clone()),
        ));
    }
}
