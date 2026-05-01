## has_seen_source

**Syntax:**
```rs
has_seen_source(self, source: &str) -> bool
```

**Description:**
Determines if the current set of entries contains any entry associated with the provided source string. This method performs a linear search over all stored records.

**Parameters:**
- `source` — The unique source identifier string that is being checked for existence in the set's entries.

**Returns:**
A boolean value that is `true` if at least one entry matches the given source, and `false` otherwise.

**Example:**
```rs
let seen_set = SeenSet::new();
// ... add some entries ...
if seen_set.has_seen_source("local_file") {
    println!("Source found in history.");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SeenEntry](SeenEntry.md)
- [SeenSet](SeenSet.md)
- [new](new.md)
- [is_duplicate](is_duplicate.md)
- [last_basis_for](last_basis_for.md)
- [last_content_hash_for](last_content_hash_for.md)
- [record](record.md)
- [reset](reset.md)
<!-- OMEN:SEE_ALSO:END -->
