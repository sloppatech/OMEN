## IndexData

**Syntax:**
```rs
struct IndexData {
    files: HashMap<String, String>,
    symbols: HashMap<String, Vec<String>>,
    repo_map: String,
    indexed: bool,
}
```

**Description:**
Holds the collected data required for indexing a repository, including file paths, symbol mappings, and state flags. It tracks whether the current dataset has already been processed to prevent redundant operations.

**Parameters:**
- `files` — A map of file names to their content or path identifiers.
- `symbols` — A map associating symbol names with a list of locations where they are defined.
- `repo_map` — A string representation of the repository mapping context.
- `indexed` — A boolean flag indicating if the data has been fully indexed.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [IndexerAdapter](IndexerAdapter.md)
- [new](new.md)
- [scan_directory](scan_directory.md)
- [extract_symbols](extract_symbols.md)
- [build_repo_map](build_repo_map.md)
- [compute_cache_key](compute_cache_key.md)
- [index_codebase](index_codebase.md)
- [search_codebase](search_codebase.md)
<!-- OMEN:SEE_ALSO:END -->
