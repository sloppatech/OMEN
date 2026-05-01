## parse_representation

**Syntax:**
```rs
fn parse_representation(args: &serde_json::Value) -> CodeRepresentation;
```

**Description:**
Parses the "representation" field from a JSON argument object to determine the desired code output format. It normalizes the input string and maps it to a corresponding `CodeRepresentation` variant, defaulting to `Code` if the value is missing or unrecognized.

**Parameters:**
- `args` — A reference to a `serde_json::Value` containing the tool arguments, expected to include a "representation" key.

**Returns:**
A `CodeRepresentation` enum value indicating the requested format (e.g., `AstNit`, `Hybrid`, or `Code`).

**Example:**
```rs
let args = serde_json::json!({ "representation": "AST(NIT)" });
let rep = parse_representation(&args); 
// Returns CodeRepresentation::AstNit
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CodeRepresentation](CodeRepresentation.md)
- [ToolCall](ToolCall.md)
- [Tool](Tool.md)
- [validate_path](validate_path.md)
- [WebSearchState](WebSearchState.md)
- [append_error_log](append_error_log.md)
- [pg_connect](pg_connect.md)
- [ReadTracker](ReadTracker.md)
<!-- OMEN:SEE_ALSO:END -->
