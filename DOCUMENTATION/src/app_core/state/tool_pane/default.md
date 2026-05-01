## default

**Syntax:**
```rs
fn default() -> Self
```

**Description:**
Creates a new instance of the `ToolPane` struct with all fields initialized to their standard empty or zero values. This implementation satisfies the `Default` trait, providing a clean slate for the tool pane state.

**Parameters:**
None

**Returns:**
A `ToolPane` instance where `tab`, `log_cursor`, and `browse_cursor` are 0; `tools` is an empty vector; and `invoke`, `inspect` are `None`.

**Example:**
```rs
let pane = ToolPane::default();
// Result: tab=0, tools=[], invoke=None, etc.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ParamField](ParamField.md)
- [UIToolDef](UIToolDef.md)
- [params_hint](params_hint.md)
- [build_param_fields](build_param_fields.md)
- [ToolInvokeState](ToolInvokeState.md)
- [ToolInspectState](ToolInspectState.md)
- [ToolPaneState](ToolPaneState.md)
<!-- OMEN:SEE_ALSO:END -->
