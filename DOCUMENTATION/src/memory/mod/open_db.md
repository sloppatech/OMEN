## open_db

**Syntax:**
```rs
pub fn open_db(path: &Path) -> Result<Connection>
```

**Description:**
Opens an SQLite database connection at the specified path and ensures the schema is initialized. Returns a `Result` containing the active `Connection` or an error if opening or initialization fails.

**Parameters:**
- `path` — A reference to a `Path` specifying the file location of the database.

**Returns:**
A `Result<Connection>`: On success, contains the opened database connection; on failure, contains the error encountered during opening or schema verification.

**Example:**
```rs
let conn = open_db(Path::new("data.db"))?;
// use conn...
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [open_sqlite](open_sqlite.md)
- [ensure_schema](ensure_schema.md)
- [MemoryTier](MemoryTier.md)
- [as_str](as_str.md)
- [parse](parse.md)
- [MemoryScope](MemoryScope.md)
- [as_str](as_str_2.md)
- [MemoryItem](MemoryItem.md)
<!-- OMEN:SEE_ALSO:END -->
