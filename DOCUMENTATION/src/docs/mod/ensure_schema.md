## ensure_schema

**Syntax:**
```rs
fn ensure_schema(conn: &Connection) -> Result<()>
```

**Description:**
Initializes or updates the database schema required for storing documentation items and enabling search capabilities. It creates the main table, handles migrations for older databases, and sets up an optional FTS5 virtual table.

**Parameters:**
- `conn` — The database connection used to execute schema modification commands.

**Returns:**
Indicates whether the schema was successfully ensured; returns an error if critical failures occur during migration or table creation.

**Example:**
```rs
ensure_schema(&db_connection)?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocHit](DocHit.md)
- [DocScope](DocScope.md)
- [open_sqlite](open_sqlite.md)
- [upsert_doc_item](upsert_doc_item.md)
- [has_fts](has_fts.md)
- [search](search.md)
- [list_ingested](list_ingested.md)
- [open_global_db](open_global_db.md)
<!-- OMEN:SEE_ALSO:END -->
