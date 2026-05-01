## append_error_log

**Syntax:**
```rs
fn append_error_log(line: &str)
```

**Description:**
Appends a timestamped error message to the `error.log` file. If the log file does not exist, it creates one automatically before writing.

**Parameters:**
- `line` — The error message string to be recorded in the log.

**Returns:**
None (Void procedure).

**Example:**
```rs
append_error_log("Failed to connect to database");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [CodeRepresentation](CodeRepresentation.md)
- [parse_representation](parse_representation.md)
- [ToolCall](ToolCall.md)
- [Tool](Tool.md)
- [validate_path](validate_path.md)
- [WebSearchState](WebSearchState.md)
- [pg_connect](pg_connect.md)
<!-- OMEN:SEE_ALSO:END -->
