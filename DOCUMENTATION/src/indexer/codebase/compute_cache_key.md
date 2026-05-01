## compute_cache_key

**Syntax:**
```rs
pub fn compute_cache_key(content: &str) -> String
```

**Description:**
Computes a unique cache key by generating an SHA-256 hash of the provided source content string. This ensures consistent identification for codebase indexing operations based on file contents.

**Parameters:**
- `content` — The input string containing the source code or text to be hashed.

**Returns:**
A hexadecimal string representation of the SHA-256 digest corresponding to the input content.

**Example:**
```rs
let key = compute_cache_key("fn main() { println!(\"Hello\"); }");
// Returns a 64-character hex string like "a1b2c3..."
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [PathAndCacheKey](PathAndCacheKey.md)
- [RefreshIndexResults](RefreshIndexResults.md)
- [IndexState](IndexState.md)
- [load](load.md)
- [compute_diff](compute_diff.md)
- [CodebaseIndexer](CodebaseIndexer.md)
- [init_tables](init_tables.md)
<!-- OMEN:SEE_ALSO:END -->
