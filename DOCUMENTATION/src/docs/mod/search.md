## search

**Syntax:**
```rs
pub fn search(conn: &Connection, scope: DocScope, query: &str, max_results: usize) -> Result<Vec<DocHit>>
```

**Description:**
Searches the documentation database for items matching the provided query string. It automatically detects whether a full-text index exists and uses an optimized FTS query or a standard SQL `LIKE` query accordingly, returning up to 50 results with snippet previews.

**Parameters:**
- `conn` — The active SQLite connection used to execute queries.
- `scope` — The documentation scope (e.g., crate, module) to filter the search context.
- `query` — The search term or phrase to match against document metadata and content.
- `max_results` — The maximum number of results to return; automatically clamped between 1 and 50.

**Returns:**
A vector of `DocHit` objects containing matching items (crate, path, signature, and a text snippet), or an error if the database schema is invalid or unreadable.

**Example:**
```rs
let hits = search(&conn, DocScope::Crate, "vector", 10)?;
for hit in hits {
    println!("Found: {} at {}", hit.signature.unwrap_or("unknown".to_string()), hit.path);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocHit](DocHit.md)
- [DocScope](DocScope.md)
- [ensure_schema](ensure_schema.md)
- [has_fts](has_fts.md)
- [open_sqlite](open_sqlite.md)
- [upsert_doc_item](upsert_doc_item.md)
- [list_ingested](list_ingested.md)
- [open_global_db](open_global_db.md)
<!-- OMEN:SEE_ALSO:END -->
