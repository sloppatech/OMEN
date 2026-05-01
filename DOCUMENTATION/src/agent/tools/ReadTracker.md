## ReadTracker

**Syntax:**
```rs
pub struct ReadTracker {
    read_counts: HashMap<String, usize>,
    last_read_hashes: HashMap<String, String>,
}
```

**Description:**
Tracks read operations for monitored resources and maintains a history of their associated content hashes.

**Example:**
```rs
// Instantiate the tracker with empty mappings
let mut tracker = ReadTracker {
    read_counts: HashMap::new(),
    last_read_hashes: HashMap::new(),
};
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
