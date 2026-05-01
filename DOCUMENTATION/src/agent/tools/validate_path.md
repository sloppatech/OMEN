## validate_path

**Syntax:**
```rs
fn validate_path(path_str: &str, security: &SecurityConfig) -> Result<PathBuf>
```

**Description:**
Resolves a path string to its canonical absolute form and enforces security restrictions based on configuration settings.

**Parameters:**
- `path_str` — The input path string to resolve; can be relative or absolute.
- `security` — Reference to the SecurityConfig containing validation rules, such as CWD restriction flags.

**Returns:**
A canonicalized PathBuf if successful; returns an error if the path cannot be resolved or violates security policies.

**Example:**
```rs
let validated = validate_path("./data/file.txt", &config)?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [CodeRepresentation](CodeRepresentation.md)
- [parse_representation](parse_representation.md)
- [ToolCall](ToolCall.md)
- [Tool](Tool.md)
- [WebSearchState](WebSearchState.md)
- [append_error_log](append_error_log.md)
- [pg_connect](pg_connect.md)
<!-- OMEN:SEE_ALSO:END -->
