## docs_search_can_filter_by_crate

**Syntax:**
```rs
fn docs_search_can_filter_by_crate()
```

**Description:**
This unit test verifies that the `search` function correctly filters documentation results by a specific crate name. It inserts two distinct documentation items and confirms that querying with a filter returns only the item associated with the specified crate.

**Parameters:**
- None (Unit Test Function)

**Returns:**
None (Test execution asserts conditions via panic if they fail).

**Example:**
```rs
// Minimal usage example of the search functionality being tested:
let hits = search(
    &conn,
    DocScope::Global,
    "Sovereign",
    10,
    Some("module_summaries"), // Filter applied here
)
.unwrap();

assert_eq!(hits.len(), 1);
assert_eq!(hits[0].krate, "module_summaries");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocScope](DocScope.md)
- [upsert_doc_item](upsert_doc_item.md)
- [search](search.md)
- [DocHit](DocHit.md)
- [open_sqlite](open_sqlite.md)
- [ensure_schema](ensure_schema.md)
- [has_fts](has_fts.md)
- [list_ingested](list_ingested.md)
<!-- OMEN:SEE_ALSO:END -->
