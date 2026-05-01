## build_repo_map

**Syntax:**
```rs
fn build_repo_map(&self, data: &IndexData) -> String
```

**Description:**
Generates a formatted string representation of the repository structure and symbol locations. It groups source files by directory, sorts them alphabetically, and lists up to 200 symbols with their file paths.

**Parameters:**
- `data` — A reference to an `IndexData` struct containing the indexed files (`files`) and symbol location data (`symbols`).

**Returns:**
A formatted string containing a tree-like view of directories/files followed by a list of top 200 symbols if any exist.

**Example:**
```rs
// Generates output like:
// src/
//   adapter.rs
//   utils.rs
// --- Symbols ---
// build_repo_map: src/indexer/adapter.rs, tests/mod.rs
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [IndexData](IndexData.md)
- [new](new.md)
- [IndexerAdapter](IndexerAdapter.md)
- [scan_directory](scan_directory.md)
- [extract_symbols](extract_symbols.md)
- [compute_cache_key](compute_cache_key.md)
- [index_codebase](index_codebase.md)
- [search_codebase](search_codebase.md)
<!-- OMEN:SEE_ALSO:END -->
