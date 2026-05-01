## scan_files

**Syntax:**
```rs
fn scan_files(&self, dir: &Path, files: &mut HashMap<String, PathAndCacheKey>)
```

**Description:**
Recursively traverses a directory tree to collect source code files and compute their cache keys. It filters out common non-source directories (like `.git` or `target`) and processes only specific file extensions into the provided map.

**Parameters:**
- `dir` — The root directory path to begin scanning from.
- `files` — A mutable reference to a hash map where relative file paths are mapped to their corresponding cache keys and absolute paths.

**Example:**
```rs
// Minimal usage example
let mut files_map: HashMap<String, PathAndCacheKey> = HashMap::new();
indexer.scan_files(&Path::new("/path/to/project"), &mut files_map);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PostgresIndexer](PostgresIndexer.md)
- [connect](connect.md)
- [client](client.md)
- [index_codebase](index_codebase.md)
- [search_codebase](search_codebase.md)
- [search_symbol](search_symbol.md)
- [generate_repo_map](generate_repo_map.md)
- [is_indexed](is_indexed.md)
<!-- OMEN:SEE_ALSO:END -->
