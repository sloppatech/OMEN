## reset

**Syntax:**
```rs
reset(&mut self)
```

**Description:**
Clears all stored entries from the internal collection, effectively resetting the state of the object.

**Parameters:**
- `self` — A mutable reference to the instance containing the set data.

**Returns:**
None (void).

**Example:**
```rs
// Assume 'seen_set' is an initialized instance
seen_set.reset(); 
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SeenEntry](SeenEntry.md)
- [SeenSet](SeenSet.md)
- [new](new.md)
- [is_duplicate](is_duplicate.md)
- [has_seen_source](has_seen_source.md)
- [last_basis_for](last_basis_for.md)
- [last_content_hash_for](last_content_hash_for.md)
- [record](record.md)
<!-- OMEN:SEE_ALSO:END -->
