## SeenSet

**Syntax:**
```rs
pub struct SeenSet {
    entries: Vec<SeenEntry>,
    max_entries: usize,
}
```

**Description:**
Represents a fixed-size set used to track unique entries, automatically managing its size based on `max_entries`. This structure ensures that only the most recent or relevant entries are retained.

**Parameters:**
(N/A - Struct definition)

**Returns:**
(N/A)

**Example:**
```rs
let my_set = SeenSet { 
    entries: Vec::new(), 
    max_entries: 10 
};
// Use methods to add or retrieve entries from the set.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SeenEntry](SeenEntry.md)
- [new](new.md)
- [is_duplicate](is_duplicate.md)
- [has_seen_source](has_seen_source.md)
- [last_basis_for](last_basis_for.md)
- [last_content_hash_for](last_content_hash_for.md)
- [record](record.md)
- [reset](reset.md)
<!-- OMEN:SEE_ALSO:END -->
