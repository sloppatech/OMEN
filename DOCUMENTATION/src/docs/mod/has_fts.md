## has_fts

**Syntax:**
```rs
fn has_fts(conn: &Connection) -> bool
```

**Description:**
Checks whether the full-text search table `docs_fts` exists within the SQLite database associated with the given connection. Returns `true` if the table is present, or `false` otherwise.

**Parameters:**
- `conn` — A reference to a `Connection` object representing an open SQLite database.

**Returns:**
A boolean value indicating the existence of the `docs_fts` table.

**Example:**
```rs
if has_fts(&db_conn) {
    println!("Full-text search is enabled.");
} else {
    println!("Full-text search table not found.");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocHit](DocHit.md)
- [DocScope](DocScope.md)
- [open_sqlite](open_sqlite.md)
- [ensure_schema](ensure_schema.md)
- [upsert_doc_item](upsert_doc_item.md)
- [search](search.md)
- [list_ingested](list_ingested.md)
- [open_global_db](open_global_db.md)
<!-- OMEN:SEE_ALSO:END -->
