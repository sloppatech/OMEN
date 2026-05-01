## open_global_db

**Syntax:**
```rs
pub fn open_global_db(path: &Path) -> Result<Connection>
```

**Description:**
Opens a global SQLite database connection at the specified path and ensures the required schema is initialized before returning. This function handles both opening the file and validating its structure in a single operation.

**Parameters:**
- `path` — A reference to a `Path` object indicating the location of the global database file on disk.

**Returns:**
A `Result<Connection>` containing the established database connection if successful, or an error describing why the open or schema check failed.

**Example:**
```rs
let db_path = Path::new("/data/global.db");
match open_global_db(db_path) {
    Ok(conn) => println!("Database opened successfully"),
    Err(e) => eprintln!("Failed to open database: {}", e),
}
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
