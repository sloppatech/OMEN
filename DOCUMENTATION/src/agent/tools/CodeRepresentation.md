## CodeRepresentation

**Syntax:**
```rs
enum CodeRepresentation {
    Code,
    AstNit,
    Hybrid,
}
```

**Description:**
Defines the available formats for representing code within the agent tools module.

**Example:**
```rs
let representation = CodeRepresentation::Hybrid;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [parse_representation](parse_representation.md)
- [ToolCall](ToolCall.md)
- [Tool](Tool.md)
- [validate_path](validate_path.md)
- [WebSearchState](WebSearchState.md)
- [append_error_log](append_error_log.md)
- [pg_connect](pg_connect.md)
- [ReadTracker](ReadTracker.md)
<!-- OMEN:SEE_ALSO:END -->
