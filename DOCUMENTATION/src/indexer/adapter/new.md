## new

**Syntax:**
```rs
pub fn new(root: PathBuf) -> Self;
```

**Description:**
Creates a new instance of the indexer adapter, initializing it with the specified root directory path. It sets up internal storage for files, symbols, and repository mappings within thread-safe containers.

**Parameters:**
- `root` — The file system path representing the root directory to be indexed.

**Returns:**
A fully initialized `Self` instance ready for indexing operations.

**Example:**
```rs
let adapter = MyAdapter::new(PathBuf::from("/path/to/repo"));
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [IndexData](IndexData.md)
- [IndexerAdapter](IndexerAdapter.md)
- [scan_directory](scan_directory.md)
- [extract_symbols](extract_symbols.md)
- [build_repo_map](build_repo_map.md)
- [compute_cache_key](compute_cache_key.md)
- [index_codebase](index_codebase.md)
- [search_codebase](search_codebase.md)
<!-- OMEN:SEE_ALSO:END -->
