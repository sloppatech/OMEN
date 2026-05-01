## open_project_db

**Syntax:**
```rs
pub fn open_project_db(path: &Path) -> Result<Connection>
```

**Description:**  
Opens an SQLite database at the specified path and ensures its schema exists before returning the connection.

**Parameters:**
- `path` — Filesystem path to the project database file.

**Returns:**
A `Result` containing a database `Connection` on success, or an error indicating failure to open/initiate the database.

**Example:**
```rs
let conn = open_project_db(&db_path)?; // Propagates errors via ? operator
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [open_sqlite](open_sqlite.md)
- [ensure_schema](ensure_schema.md)
- [DocHit](DocHit.md)
- [DocScope](DocScope.md)
- [upsert_doc_item](upsert_doc_item.md)
- [has_fts](has_fts.md)
- [search](search.md)
- [list_ingested](list_ingested.md)
<!-- OMEN:SEE_ALSO:END -->
