## scan_directory

**Syntax:**
```rs
fn scan_directory(&self, dir: &Path, data: &mut IndexData) -> Result<(), DomainError>
```

**Description:**
Recursively scans a directory and its subdirectories to collect source file contents and extract symbols for indexing. It automatically skips common non-source directories like `.git`, `target`, `node_modules`, and `.next`.

**Parameters:**
- `dir` — The root path of the directory tree to scan.
- `data` — A mutable reference to `IndexData` used to store file contents and extracted symbols.

**Returns:**
An empty result (`Ok(())`) upon successful completion or a `DomainError` if an unexpected error occurs during traversal.

**Example:**
```rs
let mut data = IndexData::default();
adapter.scan_directory(&root_path, &mut data)?;
// 'data' now contains indexed files and symbols from the directory tree.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [IndexData](IndexData.md)
- [extract_symbols](extract_symbols.md)
- [compute_cache_key](compute_cache_key.md)
- [IndexerAdapter](IndexerAdapter.md)
- [new](new.md)
- [build_repo_map](build_repo_map.md)
- [index_codebase](index_codebase.md)
- [search_codebase](search_codebase.md)
<!-- OMEN:SEE_ALSO:END -->
