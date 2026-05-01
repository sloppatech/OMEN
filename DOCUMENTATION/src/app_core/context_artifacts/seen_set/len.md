## len

**Syntax:**
```rs
len(&self) -> usize
```

**Description:**
Returns the number of entries currently stored in the set structure.

**Parameters:**
- `&self` — A reference to the current instance of the seen set artifact.

**Returns:**
The total count of unique elements contained within the set, represented as a `usize`.

**Example:**
```rs
let my_set = SeenSet::new();
my_set.add(item);
let count = my_set.len(); // count will be 1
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
