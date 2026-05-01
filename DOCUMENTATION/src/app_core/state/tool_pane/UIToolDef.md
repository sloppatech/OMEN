## UIToolDef

**Syntax:**
```rs
pub struct UIToolDef {
    name: String,
    description: String,
    schema: serde_json::Value,
}
```

**Description:**
Represents the definition of a UI tool within the state management system. It encapsulates the tool's identity, user-facing text, and its raw JSON schema configuration.

**Parameters:**
- `name` — The unique identifier or display name of the tool.
- `description` — A textual explanation of the tool's purpose for the user interface.
- `schema` — The raw JSON object defining the tool's input parameters or structure.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ParamField](ParamField.md)
- [params_hint](params_hint.md)
- [build_param_fields](build_param_fields.md)
- [ToolInvokeState](ToolInvokeState.md)
- [ToolInspectState](ToolInspectState.md)
- [ToolPaneState](ToolPaneState.md)
- [default](default.md)
<!-- OMEN:SEE_ALSO:END -->
