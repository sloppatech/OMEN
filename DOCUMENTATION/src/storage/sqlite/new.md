## new

**Syntax:**
```rs
pub fn new(path: impl AsRef<Path>) -> anyhow::Result<Self>
```

**Description:**
Initializes a new SQLite database connection at the specified path. It automatically creates and migrates required tables (`sessions`, `messages`, `scp_artifacts`, `session_last_scp`) to ensure schema compatibility, including adding legacy columns if they are missing.

**Parameters:**
- `path` — A path-like object specifying the location of the SQLite database file to open or create.

**Returns:**
A result containing the initialized instance (`Self`) on success, or an error from `anyhow::Result` if the connection fails or schema creation is invalid.

**Example:**
```rs
let db = MyStorage::new("./data/sessions.db")?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SqliteStorage](SqliteStorage.md)
- [create_session](create_session.md)
- [save_message](save_message.md)
- [load_session_history](load_session_history.md)
- [list_sessions](list_sessions.md)
- [load_session_summary](load_session_summary.md)
- [save_session_summary](save_session_summary.md)
- [delete_session](delete_session.md)
<!-- OMEN:SEE_ALSO:END -->
