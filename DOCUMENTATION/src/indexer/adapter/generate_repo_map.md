## generate_repo_map

**Syntax:**
```rs
async fn generate_repo_map(&self) -> Result<String, DomainError>
```

**Description:**
Retrieves the current repository map stored in the indexer's internal state. Returns a `Fatal` error if the codebase has not been indexed prior to this call.

**Parameters:**
None.

**Returns:**
A `String` containing the serialized repository map on success, or a `DomainError` describing why the operation failed (e.g., index not built).

**Example:**
```rs
let repo_map = indexer.generate_repo_map().await?;
println!("Repository structure:\n{}", repo_map);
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
