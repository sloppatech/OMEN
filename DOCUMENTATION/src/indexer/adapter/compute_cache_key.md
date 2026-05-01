## compute_cache_key

**Syntax:**
```rs
fn compute_cache_key(content: &str) -> String;
```

**Description:**
Computes a unique cache key by generating an SHA-256 hash of the provided content string. This function ensures consistent and deterministic keys for caching purposes based on input data.

**Parameters:**
- `content` — The input string to be hashed.

**Returns:**
A hexadecimal string representation of the SHA-256 digest of the input content.

**Example:**
```rs
// Computes a cache key for a specific document version
let key = compute_cache_key("document_v1_content");
// Result: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855" (example)
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [IndexData](IndexData.md)
- [IndexerAdapter](IndexerAdapter.md)
- [scan_directory](scan_directory.md)
- [extract_symbols](extract_symbols.md)
- [build_repo_map](build_repo_map.md)
- [index_codebase](index_codebase.md)
- [search_codebase](search_codebase.md)
<!-- OMEN:SEE_ALSO:END -->
