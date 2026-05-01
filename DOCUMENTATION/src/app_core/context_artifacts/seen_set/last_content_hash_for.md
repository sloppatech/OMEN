## last_content_hash_for

**Syntax:**
```rs
fn last_content_hash_for(&self, source: &str) -> Option<&str>
```

**Description:**
Retrieves the content hash associated with the most recently seen entry for a given source. Returns `None` if no entries exist for that source.

**Parameters:**
- `source`: The unique identifier (string) of the source to look up.

**Returns:**
An optional string slice (`&str`) containing the content hash, or `None` if the source is not found.

**Example:**
```rs
// Assuming 'seen_set' holds the context artifacts
let last_hash = seen_set.last_content_hash_for("file:///path/to/doc");

if let Some(hash) = last_hash {
    println!("Last known hash: {}", hash);
} else {
    // Handle case where source was never seen
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SeenEntry](SeenEntry.md)
- [SeenSet](SeenSet.md)
- [new](new.md)
- [is_duplicate](is_duplicate.md)
- [has_seen_source](has_seen_source.md)
- [last_basis_for](last_basis_for.md)
- [record](record.md)
- [reset](reset.md)
<!-- OMEN:SEE_ALSO:END -->
