## DocScope

**Syntax:**
```rs
pub enum DocScope {
    Global,
    Project,
}
```

**Description:**
Defines the scope of documentation visibility. Distinguishes between globally accessible artifacts and those restricted to a specific project context.

**Example:**
```rs
let scope: DocScope = DocScope::Project;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocHit](DocHit.md)
- [open_sqlite](open_sqlite.md)
- [ensure_schema](ensure_schema.md)
- [upsert_doc_item](upsert_doc_item.md)
- [has_fts](has_fts.md)
- [search](search.md)
- [list_ingested](list_ingested.md)
- [open_global_db](open_global_db.md)
<!-- OMEN:SEE_ALSO:END -->
