## SqliteStorage

**Syntax:**
```rs
pub struct SqliteStorage {
    conn: Arc<Mutex<Connection>>,
}
```

**Description:**
A storage implementation for SQLite databases that manages database connections. It wraps the connection in an `Arc` and `Mutex` to ensure thread-safe access across multiple threads.

**Parameters:**
None (Constructor parameters not shown in struct definition).

**Example:**
```rs
// Minimal usage example
let storage = SqliteStorage::new(); 
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [create_session](create_session.md)
- [save_message](save_message.md)
- [load_session_history](load_session_history.md)
- [list_sessions](list_sessions.md)
- [load_session_summary](load_session_summary.md)
- [save_session_summary](save_session_summary.md)
- [delete_session](delete_session.md)
<!-- OMEN:SEE_ALSO:END -->
