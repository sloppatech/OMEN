## ToolInvokeState

**Syntax:**
```rs
pub struct ToolInvokeState {
    pub tool_def: UIToolDef,
    pub fields: Vec<ParamField>,
    pub active_field: usize,
    pub error: Option<String>,
}
```

**Description:**
Represents the runtime state of a specific tool invocation within the application pane. It tracks the tool definition, its current parameter values, focus state, and any execution errors.

**Parameters:**
- `tool_def` — The definition metadata for the currently active tool (`UIToolDef`).
- `fields` — A vector containing one entry per parameter, holding current values or editing context.
- `active_field` — The index of the field in the `fields` vector that is currently being edited.
- `error` — An optional error message to display if the last tool execution failed.

**Example:**
```rs
// Initialize a tool state with an empty parameter list and no active field
let mut state = ToolInvokeState {
    tool_def: get_tool_definition("my_tool"),
    fields: Vec::new(),
    active_field: 0,
    error: None,
};

// Simulate an execution error
state.error = Some("Invalid input value".to_string());
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ParamField](ParamField.md)
- [UIToolDef](UIToolDef.md)
- [params_hint](params_hint.md)
- [build_param_fields](build_param_fields.md)
- [ToolInspectState](ToolInspectState.md)
- [ToolPaneState](ToolPaneState.md)
- [default](default.md)
<!-- OMEN:SEE_ALSO:END -->
