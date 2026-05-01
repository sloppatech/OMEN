## MenuAction

**Syntax:**
```rs
pub enum MenuAction {
    ClearChat,
    OpenSessions,
    OpenConfig,
    Quit,
    ToggleTerminal,
    ToggleArtifacts,
    ToggleTree,
    ToggleDebug,
    ToggleHealth,
    ToggleHost,
    ToggleReasoning,
    RefreshModels,
    SelectModel(String),
    EjectModel,
    ConfigureHost,
    ToggleSecurityConfirmation,
    ToggleSecurityCwd,
    ToggleUnsafeSelfModEdits,
    OpenSecuritySettings,
    Help,
    SelectTheme(String),
    IndexCodebase,
    OpenMcpServers,
    ConnectMcpServer(String),
    DisconnectMcpServer(String),
    DocsIngestHtml,
    ExportSession,
}
```

**Description:**
Defines the set of actionable commands available within the application's menu system to control UI states, manage models, configure hosts, and handle MCP server interactions. Each variant represents a specific user intent, with some carrying string parameters for dynamic data like model names or themes.

**Parameters:**
- `String` (in `SelectModel`, `ConnectMcpServer`, `DisconnectMcpServer`) — The name of the model or MCP server to target.
- `String` (in `SelectTheme`) — The identifier of the theme to apply.

**Returns:**
None (this is an enumeration used for event dispatching).

**Example:**
```rs
// Example: Handling a menu selection
match action {
    MenuAction::ToggleTerminal => toggle_ui_state("terminal"),
    MenuAction::SelectModel(name) => load_model(&name),
    MenuAction::ConnectMcpServer(uri) => connect_to_mcp(&uri),
    _ => handle_generic_action(),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [fill_rect](fill_rect.md)
- [MenuItem](MenuItem.md)
- [Menu](Menu.md)
- [MenuBar](MenuBar.md)
- [default_menus](default_menus.md)
- [set_models](set_models.md)
- [set_themes](set_themes.md)
- [draw_bar](draw_bar.md)
<!-- OMEN:SEE_ALSO:END -->
