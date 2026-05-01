## schema

**Syntax:**
```delphi
function schema: TJSONValue;
```

**Description:**
Returns a JSON object defining the expected parameters for the context explain tool. It specifies `max_lines` as an optional integer and `session_id` as an optional string that defaults to the current session if omitted.

**Parameters:**
None (Instance method).

**Returns:**
A `TJSONValue` containing the schema definition with type "object" and property details for `max_lines` and `session_id`.

**Example:**
```delphi
// Returns: {"type":"object","properties":{"max_lines":{"type":"integer","description":"Maximum explain lines to return (default 120)."},"session_id":{"type":"string","description":"Optional session id. When omitted, the core will inject the current session id automatically."}}}
var MySchema: TJSONValue;
MySchema := ToolInstance.schema;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ContextExplainTool](ContextExplainTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
