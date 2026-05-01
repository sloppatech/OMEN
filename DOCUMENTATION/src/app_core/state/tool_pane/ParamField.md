## ParamField

**Syntax:**
```rs
pub struct ParamField {
    name: String,
    description: String,
    type_hint: String,
    required: bool,
    buffer: String,
    cursor: usize,
}
```

**Description:**
Represents a single input parameter field within the tool pane state, tracking its metadata and current user input status. It encapsulates the field's identity, expected data type, requirement status, and editing context.

**Parameters:**
- `name` — The identifier or label of the parameter.
- `description` — A human-readable explanation of the parameter's purpose.
- `type_hint` — A string indicating the expected data type for validation or UI hints.
- `required` — Indicates whether a value must be provided for this field.
- `buffer` — The current text content entered by the user.
- `cursor` — The current position of the text cursor within the buffer (0-based index).

**Returns:**
None (Structure definition only).

**Example:**
```rs
let my_field = ParamField {
    name: String::from("filename"),
    description: String::from("Input file path"),
    type_hint: String::from("Path"),
    required: true,
    buffer: String::from(""),
    cursor: 0,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [UIToolDef](UIToolDef.md)
- [params_hint](params_hint.md)
- [build_param_fields](build_param_fields.md)
- [ToolInvokeState](ToolInvokeState.md)
- [ToolInspectState](ToolInspectState.md)
- [ToolPaneState](ToolPaneState.md)
- [default](default.md)
<!-- OMEN:SEE_ALSO:END -->
