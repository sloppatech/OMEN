## ReadResult

**Syntax:**
```rs
pub enum ReadResult {
    Fresh,
    Cached(usize),
    Blocked(usize),
}
```

**Description:**
Represents the outcome of a read operation within an agent tool, indicating whether data was fetched directly, retrieved from cache, or blocked.

**Parameters:**
- *None* (Enum definition)

**Returns:**
N/A (This is a type definition).

**Example:**
```rs
// Handling different ReadResult states
match result {
    ReadResult::Fresh => println!("Data fetched fresh."),
    ReadResult::Cached(count) => println!("Hit cache with {} entries.", count),
    ReadResult::Blocked(waiters) => println!("Read blocked, {} waiters.", waiters),
}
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
