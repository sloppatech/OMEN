## IndexerAdapter

**Syntax:**
```rs
pub struct IndexerAdapter {
    root: PathBuf,
    data: Arc<Mutex<IndexData>>,
}
```

**Description:**
Represents an adapter for the indexer containing the root path and thread-safe shared index state.

**Parameters:**
- `root` — The filesystem path representing the root directory.
- `data` — The shared, mutex-protected container holding index data.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [IndexData](IndexData.md)
- [new](new.md)
- [scan_directory](scan_directory.md)
- [extract_symbols](extract_symbols.md)
- [build_repo_map](build_repo_map.md)
- [compute_cache_key](compute_cache_key.md)
- [index_codebase](index_codebase.md)
- [search_codebase](search_codebase.md)
<!-- OMEN:SEE_ALSO:END -->
