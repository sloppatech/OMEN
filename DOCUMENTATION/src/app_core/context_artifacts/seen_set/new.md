## new

**Syntax:**
```rs
new(max_entries: usize): Self
```

**Description:**
Creates a new instance of the set with a specified maximum number of entries allowed.

**Parameters:**
- `max_entries` — The maximum capacity this set can hold before potentially trimming or failing to insert.

**Example:**
```rs
// Creates a new seen set limited to 100 entries.
let my_seen_set = SeenSet::new(100);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SeenEntry](SeenEntry.md)
- [SeenSet](SeenSet.md)
- [is_duplicate](is_duplicate.md)
- [has_seen_source](has_seen_source.md)
- [last_basis_for](last_basis_for.md)
- [last_content_hash_for](last_content_hash_for.md)
- [record](record.md)
- [reset](reset.md)
<!-- OMEN:SEE_ALSO:END -->
