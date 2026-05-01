## validate_ident

**Syntax:**
```rs
fn validate_ident(ident: &str) -> Result<()>
```

**Description:**
Validates that a database schema identifier is non-empty and contains only ASCII alphanumeric characters or underscores. Returns an error if the input fails these validation rules.

**Parameters:**
- `ident` — The string slice representing the schema name to validate.

**Returns:**
- `Ok(())` if the identifier is valid; otherwise, a formatted error message describing why the name was rejected.

**Example:**
```rs
// Valid usage
validate_ident("user_123")?; 

// Invalid usage (contains hyphen)
validate_ident("user-123")?; // Returns Err("Invalid schema name 'user-123': only [a-zA-Z0-9_] allowed")
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PostgresStorage](PostgresStorage.md)
- [connect](connect.md)
- [sessions_table](sessions_table.md)
- [messages_table](messages_table.md)
- [init](init.md)
- [create_session](create_session.md)
- [save_message](save_message.md)
- [load_session_history](load_session_history.md)
<!-- OMEN:SEE_ALSO:END -->
