## open_sqlite

**Syntax:**
```rs
fn open_sqlite(path: &Path) -> Result<Connection>
```

**Description:**
Opens an SQLite database connection at the specified path in read-write mode. Automatically creates the database file if it does not exist and enables full mutex functionality for thread safety.

**Parameters:**
- `path` — A reference to a `Path` specifying the location of the database file.

**Returns:**
A `Result<Connection>` containing the opened database connection on success, or an error if the operation fails.

**Example:**
```rs
let conn = open_sqlite(&path_to_db)?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MemoryTier](MemoryTier.md)
- [as_str](as_str.md)
- [parse](parse.md)
- [MemoryScope](MemoryScope.md)
- [as_str](as_str_2.md)
- [MemoryItem](MemoryItem.md)
- [ensure_schema](ensure_schema.md)
- [open_db](open_db.md)
<!-- OMEN:SEE_ALSO:END -->
