use crate::app_core::state::model::UIModelState;
use crate::config::Config;
use crate::ui::menu::MenuBar;
use crate::ui::theme_manager::ThemeManager;

use super::App;

impl App {
    pub(super) fn update_menu_state(&mut self) {
        apply_menu_state(
            &mut self.menu_bar,
            &self.model_state,
            &self.config,
            self.ui_state.unsafe_selfmod_enabled,
            &self.theme_manager,
        );
    }

    pub fn refresh_themes(&mut self) {
        apply_theme_menu(&mut self.menu_bar, &self.config, &self.theme_manager);
    }
}

pub(crate) fn apply_menu_state(
    menu_bar: &mut MenuBar,
    model_state: &UIModelState,
    config: &Config,
    unsafe_selfmod_enabled: bool,
    theme_manager: &ThemeManager,
) {
    let current_display_model = model_state.loaded_id.as_deref().unwrap_or("");
    menu_bar.set_models(
        &model_state.available,
        current_display_model,
        config.llm.reasoning_mode,
    );
    menu_bar.set_unsafe_selfmod_status(unsafe_selfmod_enabled);
    menu_bar.set_security_confirmation_status(config.security.require_confirmation);
    menu_bar.set_restrict_to_cwd_status(config.security.restrict_to_cwd);
    apply_theme_menu(menu_bar, config, theme_manager);
}

pub(super) fn apply_theme_menu(
    menu_bar: &mut MenuBar,
    config: &Config,
    theme_manager: &ThemeManager,
) {
    let mut themes = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&theme_manager.themes_dir) {
        for entry in entries.filter_map(|e| e.ok()) {
            if entry.path().extension().and_then(|s| s.to_str()) == Some("toml") {
                if let Some(stem) = entry.path().file_stem().and_then(|s| s.to_str()) {
                    themes.push(stem.to_string());
                }
            }
        }
    }
    if themes.is_empty() {
        themes.push("CorporateAmber".to_string());
        themes.push("IbmBlue".to_string());
    }
    themes.sort();
    menu_bar.set_themes(&themes, &config.ui.theme);
}
