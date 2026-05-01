## client

**Syntax:**
```rs
pub fn client(&self) -> Arc<Client>
```

**Description:**
Returns a thread-safe shared reference to the underlying database client instance used by this indexer.

**Returns:**
An `Arc<Client>` clone that allows concurrent access to the connection handler from multiple threads without additional locking.

**Example:**
```rs
let db_client = indexer.client();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PostgresIndexer](PostgresIndexer.md)
- [connect](connect.md)
- [scan_files](scan_files.md)
- [index_codebase](index_codebase.md)
- [search_codebase](search_codebase.md)
- [search_symbol](search_symbol.md)
- [generate_repo_map](generate_repo_map.md)
- [is_indexed](is_indexed.md)
<!-- OMEN:SEE_ALSO:END -->
