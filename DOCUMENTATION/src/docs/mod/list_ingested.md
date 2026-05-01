## list_ingested

**Syntax:**
```rs
pub fn list_ingested(conn: &Connection) -> Result<Vec<(String, usize, Option<String>)>>
```

**Description:**
Executes a schema check and queries the `docs_items` table to retrieve a summary of ingested crates. It returns a vector containing tuples with the crate name, item count, and the maximum Rust version found for each entry.

**Parameters:**
- `conn` — A reference to an active database connection used to execute the query.

**Returns:**
A `Result` containing a vector of tuples `(String, usize, Option<String>)`, representing `(crate_name, item_count, max_rust_version)` respectively.

**Example:**
```rs
let summary = list_ingested(&conn)?;
for (name, count, version) in summary {
    println!("{}: {} items (max rust: {:?})", name, count, version);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ensure_schema](ensure_schema.md)
- [DocHit](DocHit.md)
- [DocScope](DocScope.md)
- [open_sqlite](open_sqlite.md)
- [upsert_doc_item](upsert_doc_item.md)
- [has_fts](has_fts.md)
- [search](search.md)
- [open_global_db](open_global_db.md)
<!-- OMEN:SEE_ALSO:END -->
