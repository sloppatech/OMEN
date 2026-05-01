## upsert_doc_item

**Syntax:**
```rs
pub fn upsert_doc_item(
    conn: &Connection,
    krate: &str,
    path: &str,
    signature: Option<&str>,
    docs: Option<&str>,
    url: Option<&str>,
    rust_version: Option<&str>,
) -> Result<()>
```

**Description:**
Inserts a new documentation item into the database or updates an existing one based on crate and path. It ensures the schema exists and performs a best-effort update to the full-text search table.

**Parameters:**
- `conn` — The active database connection used for SQL operations.
- `krate` — The name of the Rust crate containing the item.
- `path` — The unique path identifying the documentation item within the crate.
- `signature` — Optional function or type signature string.
- `docs` — Optional raw documentation comment text.
- `url` — Optional URL reference for the item (e.g., to external docs).
- `rust_version` — Optional version of Rust used to build the documentation.

**Returns:**
Returns an error if the database operation fails or schema initialization is unsuccessful; otherwise returns a successful unit result.

**Example:**
```rs
upsert_doc_item(&conn, "my_crate", "foo::Bar", Some("pub fn bar()"), None, None, None)?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ensure_schema](ensure_schema.md)
- [DocHit](DocHit.md)
- [DocScope](DocScope.md)
- [open_sqlite](open_sqlite.md)
- [has_fts](has_fts.md)
- [search](search.md)
- [list_ingested](list_ingested.md)
- [open_global_db](open_global_db.md)
<!-- OMEN:SEE_ALSO:END -->
