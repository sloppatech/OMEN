## params_hint

**Syntax:**
```rs
pub fn params_hint(&self) -> String;
```

**Description:**
Generates a comma-separated string listing the parameter names defined in the current schema, marking optional parameters with a trailing question mark (`?`). It intelligently handles schemas where parameters are located either directly under `parameters` or nested within a `function` object.

**Parameters:**
None (This is an instance method on the tool pane state).

**Returns:**
A string containing parameter names separated by commas. Required parameters appear as-is, while optional ones are suffixed with `?`. If no properties are found, returns an empty string.

**Example:**
```rs
// Given a schema where "mode" is required and "timeout" is optional:
let hint = tool_pane.params_hint();
// Result: "mode, timeout?"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ParamField](ParamField.md)
- [UIToolDef](UIToolDef.md)
- [build_param_fields](build_param_fields.md)
- [ToolInvokeState](ToolInvokeState.md)
- [ToolInspectState](ToolInspectState.md)
- [ToolPaneState](ToolPaneState.md)
- [default](default.md)
<!-- OMEN:SEE_ALSO:END -->
