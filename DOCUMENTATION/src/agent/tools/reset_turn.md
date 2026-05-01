## reset_turn

**Syntax:**
```rs
pub fn reset_turn(&mut self)
```

**Description:**
Clears accumulated read counts for the current turn while preserving last read hashes to maintain staleness detection across turns.

**Example:**
```rs
agent.reset_turn();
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
