## check_stale

**Syntax:**
```rs
pub fn check_stale(&self, path: &str, current_content: &str) -> Option<String>
```

**Description:**
Checks if a file was modified externally since it was last read by comparing hash values. Returns a warning message if the content has changed, otherwise returns None.

**Parameters:**
- `path` — The file path to check for staleness
- `current_content` — Current content of the file to compare against stored hash

**Returns:**
Description of the return value (functions only).
Some(String) with a warning message if the file was modified externally, None if still valid.

**Example:**
```rs
let warning = tool.check_stale("/etc/config.txt", new_content);
if let Some(msg) = warning {
    println!("{}", msg);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [compute_hash](compute_hash.md)
- [CodeRepresentation](CodeRepresentation.md)
- [parse_representation](parse_representation.md)
- [ToolCall](ToolCall.md)
- [Tool](Tool.md)
- [validate_path](validate_path.md)
- [WebSearchState](WebSearchState.md)
- [append_error_log](append_error_log.md)
<!-- OMEN:SEE_ALSO:END -->
