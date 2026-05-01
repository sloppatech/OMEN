## is_indexed

**Syntax:**
```rs
fn is_indexed(&self) -> bool
```

**Description:**
Checks if the adapter's internal data has been marked as indexed. It safely handles lock contention by defaulting to false on failure.

**Returns:**
`true` if the data is indexed; `false` otherwise (including when locking fails).

**Example:**
```rs
if adapter.is_indexed() {
    println!("Adapter already processed.");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [IndexData](IndexData.md)
- [IndexerAdapter](IndexerAdapter.md)
- [new](new.md)
- [scan_directory](scan_directory.md)
- [extract_symbols](extract_symbols.md)
- [build_repo_map](build_repo_map.md)
- [compute_cache_key](compute_cache_key.md)
- [index_codebase](index_codebase.md)
<!-- OMEN:SEE_ALSO:END -->
