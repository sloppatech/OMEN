use crate::ui::theme::Theme;
use anyhow::Result;
use std::fs;
use std::path::PathBuf;

pub struct ThemeManager {
    pub themes_dir: PathBuf,
    pub active_theme: Theme,
    pub available_themes: Vec<String>,
}

impl ThemeManager {
    pub fn new(themes_dir: PathBuf, initial_theme_name: &str) -> Self {
        let mut manager = Self {
            themes_dir,
            active_theme: Theme::corporate_amber(), // Default
            available_themes: Vec::new(),
        };
        manager.refresh();
        if let Ok(theme) = Theme::load_from_dir(&manager.themes_dir, initial_theme_name) {
            manager.active_theme = theme;
        }
        manager
    }

    pub fn refresh(&mut self) {
        self.available_themes = Vec::new();
        if let Ok(entries) = fs::read_dir(&self.themes_dir) {
            for entry in entries.flatten() {
                if let Some(name) = entry.file_name().to_str() {
                    if name.ends_with(".toml") {
                        self.available_themes
                            .push(name.trim_end_matches(".toml").to_string());
                    }
                }
            }
        }
        // Always include hardcoded fallbacks if not present
        if !self
            .available_themes
            .contains(&"CorporateAmber".to_string())
        {
            self.available_themes.push("CorporateAmber".to_string());
        }
        if !self.available_themes.contains(&"IbmBlue".to_string()) {
            self.available_themes.push("IbmBlue".to_string());
        }
    }

    pub fn set_theme(&mut self, name: &str) -> Result<()> {
        let theme = Theme::load_from_dir(&self.themes_dir, name)?;
        self.active_theme = theme;
        Ok(())
    }
}
