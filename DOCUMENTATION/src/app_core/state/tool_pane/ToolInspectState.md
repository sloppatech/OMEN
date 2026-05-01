## ToolInspectState

**Syntax:**
```rs
pub struct ToolInspectState {
    pub name: String,
    pub args: String,
    pub status: String,
    pub elapsed_ms: Option<u64>,
}
```

**Description:**
Represents the runtime state of an inspection tool session. Tracks execution metadata including identifiers, arguments, current status, and timing data.

**Example:**
```rs
let inspect = ToolInspectState {
    name: "Deep Scan".into(),
    args: "--recursive".into(),
    status: "running".into(),
    elapsed_ms: Some(420),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ParamField](ParamField.md)
- [UIToolDef](UIToolDef.md)
- [params_hint](params_hint.md)
- [build_param_fields](build_param_fields.md)
- [ToolInvokeState](ToolInvokeState.md)
- [ToolPaneState](ToolPaneState.md)
- [default](default.md)
<!-- OMEN:SEE_ALSO:END -->
