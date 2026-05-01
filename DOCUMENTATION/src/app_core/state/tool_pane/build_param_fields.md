## build_param_fields

**Syntax:**
```rs
pub fn build_param_fields(&self) -> Vec<ParamField>
```

**Description:**
Constructs a vector of `ParamField` structures by parsing the function's JSON schema parameters. It extracts parameter names, descriptions, types, and required status to initialize UI field states.

**Parameters:**
- No input parameters (reads from `self.schema`).

**Returns:**
A `Vec<ParamField>` containing initialized fields derived from the schema properties, or an empty vector if no properties are found.

**Example:**
```rs
let fields = tool_pane.build_param_fields();
// Returns: [ParamField { name: "user_id", description: "...", type_hint: "string", ... }, ...]
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ParamField](ParamField.md)
- [UIToolDef](UIToolDef.md)
- [params_hint](params_hint.md)
- [ToolInvokeState](ToolInvokeState.md)
- [ToolInspectState](ToolInspectState.md)
- [ToolPaneState](ToolPaneState.md)
- [default](default.md)
<!-- OMEN:SEE_ALSO:END -->
