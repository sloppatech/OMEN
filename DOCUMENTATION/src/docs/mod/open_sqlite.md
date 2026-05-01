## open_sqlite

**Syntax:**
```rs
fn open_sqlite(path: &Path) -> Result<Connection>
```

**Description:**
Opens an SQLite database file for read-write access, creating the file if it does not exist. It establishes a connection with full mutex support to ensure thread safety within the same process.

**Parameters:**
- `path` — The file system path pointing to the SQLite database file to open or create.

**Returns:**
A `Result<Connection>` containing the opened database connection upon success, or an error if the operation fails.

**Example:**
```rs
// minimal usage example
let conn = open_sqlite(Path::new("my_database.db"))?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocHit](DocHit.md)
- [DocScope](DocScope.md)
- [ensure_schema](ensure_schema.md)
- [upsert_doc_item](upsert_doc_item.md)
- [has_fts](has_fts.md)
- [search](search.md)
- [list_ingested](list_ingested.md)
- [open_global_db](open_global_db.md)
<!-- OMEN:SEE_ALSO:END -->
