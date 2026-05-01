## ToolCall

**Syntax:**
```rs
pub struct ToolCall {
    pub name: String,
    pub arguments: serde_json::Value,
    pub id: String,
}
```

**Description:**
Represents a request to invoke an external tool with a specific identifier and parameters. It aggregates the tool's name, its input data in JSON format, and a unique execution ID.

**Parameters:**
- `name` — The string identifier of the tool being requested.
- `arguments` — The input parameters for the tool, stored as a generic JSON value.
- `id` — A unique string used to track or reference this specific call instance.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CodeRepresentation](CodeRepresentation.md)
- [parse_representation](parse_representation.md)
- [Tool](Tool.md)
- [validate_path](validate_path.md)
- [WebSearchState](WebSearchState.md)
- [append_error_log](append_error_log.md)
- [pg_connect](pg_connect.md)
- [ReadTracker](ReadTracker.md)
<!-- OMEN:SEE_ALSO:END -->
