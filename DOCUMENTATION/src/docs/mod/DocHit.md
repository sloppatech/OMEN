## DocHit

**Syntax:**
```rs
pub struct DocHit {
    pub scope: DocScope,
    pub krate: String,
    pub path: String,
    pub signature: Option<String>,
    pub snippet: Option<String>,
}
```

**Description:**
Represents a single search result containing documentation details for a specific item. It aggregates the namespace, full identifier path, and optional code signatures or snippets.

**Parameters:**
- `scope` — The scope in which this document was found (`DocScope`).
- `krate` — The name of the crate where the item is defined.
- `path` — The dot-separated path identifying the item within its crate (e.g., `std::string::String`).
- `signature` — Optional string representation of the item's signature.
- `snippet` — Optional string containing a code snippet relevant to the documentation.

**Returns:**
N/A (Struct definition only).

**Example:**
```rs
let hit = DocHit {
    scope: DocScope::Public,
    krate: "std".to_string(),
    path: "vec::Vec".to_string(),
    signature: Some("pub struct Vec<T, A = Global>".to_string()),
    snippet: None,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocScope](DocScope.md)
- [open_sqlite](open_sqlite.md)
- [ensure_schema](ensure_schema.md)
- [upsert_doc_item](upsert_doc_item.md)
- [has_fts](has_fts.md)
- [search](search.md)
- [list_ingested](list_ingested.md)
- [open_global_db](open_global_db.md)
<!-- OMEN:SEE_ALSO:END -->
