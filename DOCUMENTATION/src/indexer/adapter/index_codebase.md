## index_codebase

**Syntax:**
```rs
async fn index_codebase(&self) -> Result<(), DomainError>
```

**Description:**
Synchronizes the internal state by clearing existing file and symbol data, scans the root directory to repopulate it, builds a repository map, and marks the index as updated. This operation handles potential scan errors by resetting the indexed flag before returning the result.

**Parameters:**
None.

**Returns:**
`Ok(())` if the indexing process completes successfully; `Err(DomainError)` if scanning the directory fails or an unexpected error occurs during execution.

**Example:**
```rs
// Usage within an async context
let indexer = Indexer::new(root_path);
if let Err(e) = indexer.index_codebase().await {
    eprintln!("Indexing failed: {}", e);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [scan_directory](scan_directory.md)
- [build_repo_map](build_repo_map.md)
- [IndexData](IndexData.md)
- [IndexerAdapter](IndexerAdapter.md)
- [new](new.md)
- [extract_symbols](extract_symbols.md)
- [compute_cache_key](compute_cache_key.md)
- [search_codebase](search_codebase.md)
<!-- OMEN:SEE_ALSO:END -->
