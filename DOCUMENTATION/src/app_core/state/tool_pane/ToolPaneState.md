## ToolPaneState

**Syntax:**
```rs
pub struct ToolPaneState {
    pub tab: usize,
    pub log_cursor: usize,
    pub browse_cursor: usize,
    pub tools: Vec<UIToolDef>,
    pub invoke: Option<ToolInvokeState>,
    pub inspect: Option<ToolInspectState>,
}
```

**Description:**
Represents the persistent state of the application's Tool Pane, managing tab selection, list cursors, available tool definitions, and active overlay states. It is refreshed when the pane gains focus to update the registry of tools.

**Parameters:**
- `tab` — Current active pane index (0 = Log, 1 = Browse).
- `log_cursor` — Current cursor position within the Log tab list.
- `browse_cursor` — Current cursor position within the Browse tab list.
- `tools` — Vector of available tools retrieved from the ToolRegistry.
- `invoke` — Optional state for an active "invoke tool" overlay.
- `inspect` — Optional state for an active "inspect log entry" overlay.

**Example:**
```rs
// Initialize a default pane state with Log tab selected and no overlays
let mut state = ToolPaneState {
    tab: 0,
    log_cursor: 0,
    browse_cursor: 0,
    tools: Vec::new(),
    invoke: None,
    inspect: None,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [UIToolDef](UIToolDef.md)
- [ToolInvokeState](ToolInvokeState.md)
- [ToolInspectState](ToolInspectState.md)
- [ParamField](ParamField.md)
- [params_hint](params_hint.md)
- [build_param_fields](build_param_fields.md)
- [default](default.md)
<!-- OMEN:SEE_ALSO:END -->
