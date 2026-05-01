## last_basis_for

**Syntax:**
```rs
fn last_basis_for(&self, source: &str) -> Option<&str>
```

**Description:**
Retrieves the basis hash associated with the most recently seen entry originating from a specified source. Returns `None` if no such entry exists.

**Parameters:**
- `source`: The unique identifier (string) of the data source to search for.

**Returns:**
An `Option<&str>` containing the string slice representing the last recorded basis hash, or `None`.

**Example:**
```rs
// Assuming 'seen_set' is an instance of the context structure
if let Some(basis) = seen_set.last_basis_for("api_endpoint") {
    println!("Last basis for endpoint: {}", basis);
} else {
    println!("No basis found for this source.");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SeenEntry](SeenEntry.md)
- [SeenSet](SeenSet.md)
- [new](new.md)
- [is_duplicate](is_duplicate.md)
- [has_seen_source](has_seen_source.md)
- [last_content_hash_for](last_content_hash_for.md)
- [record](record.md)
- [reset](reset.md)
<!-- OMEN:SEE_ALSO:END -->
