use serde::{Deserialize, Serialize};

use crate::app_core::state::focus::Focus;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PaneId {
    Terminal,
    Artifacts,
    Tree,
    Debug,
    Host,
    Security,
    Help,
    Sessions,
    McpServers,
    Config,
    Plan,
    Health,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiChromeState {
    pub focus: Focus,
    pub last_center_focus: Focus,
    pub last_right_focus: Focus,

    pub show_terminal: bool,
    pub show_artifacts: bool,
    pub show_tree: bool,
    pub show_debug: bool,
    pub show_host: bool,
    pub show_security: bool,
    pub show_help: bool,
    pub show_sessions: bool,
    pub show_mcp_servers: bool,
    pub show_config: bool,
    pub show_plan: bool,
    pub show_health: bool,

    pub help_scroll: u16,
    pub mcp_cursor: usize,
}

impl Default for UiChromeState {
    fn default() -> Self {
        Self {
            focus: Focus::Input,
            last_center_focus: Focus::Input,
            last_right_focus: Focus::Artifact,

            show_terminal: false,
            show_artifacts: true,
            show_tree: true,
            show_debug: true,
            show_host: false,
            show_security: false,
            show_help: false,
            show_sessions: false,
            show_mcp_servers: false,
            show_config: false,
            show_plan: false,
            show_health: false,

            help_scroll: 0,
            mcp_cursor: 0,
        }
    }
}

impl UiChromeState {
    pub fn from_config(config: &crate::config::Config) -> Self {
        Self {
            show_terminal: config.ui.show_terminal,
            show_artifacts: config.ui.show_artifacts,
            show_tree: config.ui.show_tree,
            show_debug: config.ui.show_debug,
            show_host: config.ui.show_host,
            ..Self::default()
        }
    }

    pub fn set_focus(&mut self, focus: Focus) {
        let mut target = focus;

        // Clamp focus to visible panes.
        if target == Focus::Tree && !self.show_tree {
            target = self.last_center_focus;
        }
        if (target == Focus::Artifact || target == Focus::Debug) && !self.show_artifacts {
            target = self.last_center_focus;
        }
        if target == Focus::Debug && !self.show_debug {
            target = Focus::Artifact;
        }

        self.focus = target;
        match target {
            Focus::Chat | Focus::Input => self.last_center_focus = target,
            Focus::Artifact | Focus::Debug => self.last_right_focus = target,
            _ => {}
        }
    }

    pub fn set_pane_visible(&mut self, pane: PaneId, visible: bool) {
        match pane {
            PaneId::Terminal => self.show_terminal = visible,
            PaneId::Artifacts => self.show_artifacts = visible,
            PaneId::Tree => self.show_tree = visible,
            PaneId::Debug => self.show_debug = visible,
            PaneId::Host => self.show_host = visible,
            PaneId::Security => self.show_security = visible,
            PaneId::Help => self.show_help = visible,
            PaneId::Sessions => self.show_sessions = visible,
            PaneId::McpServers => self.show_mcp_servers = visible,
            PaneId::Config => self.show_config = visible,
            PaneId::Plan => self.show_plan = visible,
            PaneId::Health => self.show_health = visible,
        }

        // If we just hid the currently-focused pane, fall back to Input.
        let focus_hidden = match self.focus {
            Focus::Tree => !self.show_tree,
            Focus::Terminal => !self.show_terminal,
            Focus::Artifact => !self.show_artifacts,
            Focus::Debug => !self.show_debug,
            Focus::Security => !self.show_security,
            Focus::Sessions => !self.show_sessions,
            Focus::McpServers => !self.show_mcp_servers,
            Focus::Config => !self.show_config,
            Focus::HostInput => !self.show_host,
            _ => false,
        };
        if focus_hidden {
            self.set_focus(Focus::Input);
        }
    }

    pub fn toggle_pane(&mut self, pane: PaneId) {
        let current = match pane {
            PaneId::Terminal => self.show_terminal,
            PaneId::Artifacts => self.show_artifacts,
            PaneId::Tree => self.show_tree,
            PaneId::Debug => self.show_debug,
            PaneId::Host => self.show_host,
            PaneId::Security => self.show_security,
            PaneId::Help => self.show_help,
            PaneId::Sessions => self.show_sessions,
            PaneId::McpServers => self.show_mcp_servers,
            PaneId::Config => self.show_config,
            PaneId::Plan => self.show_plan,
            PaneId::Health => self.show_health,
        };
        self.set_pane_visible(pane, !current);
    }
}
