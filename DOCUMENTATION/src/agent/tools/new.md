## new

**Syntax:**
```rs
pub fn new() -> Self;
```

**Description:**
Creates a new instance of the agent tool by returning a default-initialized value. This is a convenience constructor that delegates to the `Default` trait implementation.

**Parameters:**
None.

**Returns:**
A new instance of the type with all fields set to their default values.

**Example:**
```rs
let tool = MyTool::new();
// Equivalent to let tool = MyTool::default();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CodeRepresentation](CodeRepresentation.md)
- [parse_representation](parse_representation.md)
- [ToolCall](ToolCall.md)
- [Tool](Tool.md)
- [validate_path](validate_path.md)
- [WebSearchState](WebSearchState.md)
- [append_error_log](append_error_log.md)
- [pg_connect](pg_connect.md)
<!-- OMEN:SEE_ALSO:END -->
