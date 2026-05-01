## is_indexed

**Syntax:**
```rs
fn is_indexed(&self) -> bool
```

**Description:**
Determines whether the internal state of the indexer has been initialized and currently holds a value.

**Returns:**
`true` if the indexed state exists within the mutex lock; otherwise, `false`.

**Example:**
```rs
let indexer = PostgresIndexer::new();
if !indexer.is_indexed() {
    // Handle uninitialized state
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PostgresIndexer](PostgresIndexer.md)
- [connect](connect.md)
- [client](client.md)
- [scan_files](scan_files.md)
- [index_codebase](index_codebase.md)
- [search_codebase](search_codebase.md)
- [search_symbol](search_symbol.md)
- [generate_repo_map](generate_repo_map.md)
<!-- OMEN:SEE_ALSO:END -->
