## is_duplicate

**Syntax:**
```rs
is_duplicate(&self, source: &str, content_hash: &str) -> bool
```

**Description:**
Checks if an entry already exists within the set corresponding to the given source and content hash combination.

**Parameters:**
- `source` — The unique identifier or source name of the artifact.
- `content_hash` — The cryptographic hash representing the content of the artifact.

**Returns:**
Returns `true` if an entry with matching source and content hash is found, otherwise returns `false`.

**Example:**
```rs
let exists = seen_set.is_duplicate("file:///a/b", "abcdef12345");
// If 'exists' is true, the artifact has been seen before.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SeenEntry](SeenEntry.md)
- [SeenSet](SeenSet.md)
- [new](new.md)
- [has_seen_source](has_seen_source.md)
- [last_basis_for](last_basis_for.md)
- [last_content_hash_for](last_content_hash_for.md)
- [record](record.md)
- [reset](reset.md)
<!-- OMEN:SEE_ALSO:END -->
