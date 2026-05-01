use crate::ui::tree_view::TreeView;

pub struct PaneLayoutState {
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
    pub mcp_cursor: usize,
    pub help_scroll: u16,
    pub health_scroll: u16,
    pub tree: TreeView,
}

impl Default for PaneLayoutState {
    fn default() -> Self {
        Self {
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
            mcp_cursor: 0,
            help_scroll: 0,
            health_scroll: 0,
            tree: TreeView::new(std::env::current_dir().unwrap_or_else(|_| ".".into())),
        }
    }
}

impl PaneLayoutState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_config(config: &crate::Config) -> Self {
        Self {
            show_terminal: config.ui.show_terminal,
            show_artifacts: config.ui.show_artifacts,
            show_tree: config.ui.show_tree,
            show_debug: config.ui.show_debug,
            show_host: config.ui.show_host,
            ..Self::default()
        }
    }
}
