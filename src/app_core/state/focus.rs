use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Focus {
    Tree,
    Chat,
    Input,
    Artifact,
    Debug,
    Terminal,
    Menu,
    Security,
    HostInput,
    DocsIngest,
    Sessions,
    McpServers,
    Config,
    ToolPane,
}

impl Default for Focus {
    fn default() -> Self {
        Focus::Input
    }
}
