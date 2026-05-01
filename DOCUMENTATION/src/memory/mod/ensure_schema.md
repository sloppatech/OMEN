## ensure_schema

**Syntax:**
```rs
fn ensure_schema(conn: &Connection) -> Result<()>
```

**Description:**
Ensures the existence of the database schema required for memory storage. It creates the `memory_items` table and a supporting index, then attempts to create an FTS5 virtual table for full-text search without failing if it already exists.

**Parameters:**
- `conn` — A reference to an open SQLite connection where the schema will be initialized.

**Returns:**
Result indicating success or failure of creating the primary table and index. The attempt to create the FTS5 table is best-effort and does not affect the return value if it fails.

**Example:**
```rs
let conn = Connection::open("memory.db")?;
ensure_schema(&conn)?;
// Schema (table, index, fts) is now guaranteed at this point.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MemoryTier](MemoryTier.md)
- [as_str](as_str.md)
- [parse](parse.md)
- [MemoryScope](MemoryScope.md)
- [as_str](as_str_2.md)
- [MemoryItem](MemoryItem.md)
- [open_sqlite](open_sqlite.md)
- [open_db](open_db.md)
<!-- OMEN:SEE_ALSO:END -->
