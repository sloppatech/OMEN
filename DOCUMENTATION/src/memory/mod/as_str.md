## as_str

**Syntax:**
```rs
pub fn as_str(self) -> &'static str;
```

**Description:**
Converts a `MemoryTier` enum instance into its corresponding string representation. This method consumes the value and returns a static string slice indicating the tier type.

**Parameters:**
None (consumes `self`).

**Returns:**
A `&'static str` representing the memory tier: "working", "episodic", or "factual".

**Example:**
```rs
let tier = MemoryTier::Factual;
let name = tier.as_str(); // name is "factual"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MemoryTier](MemoryTier.md)
- [as_str](as_str_2.md)
- [parse](parse.md)
- [MemoryScope](MemoryScope.md)
- [MemoryItem](MemoryItem.md)
- [open_sqlite](open_sqlite.md)
- [ensure_schema](ensure_schema.md)
- [open_db](open_db.md)
<!-- OMEN:SEE_ALSO:END -->
