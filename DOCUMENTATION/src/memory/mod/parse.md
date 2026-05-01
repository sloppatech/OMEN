## parse

**Syntax:**
```rs
pub fn parse(s: &str) -> Option<MemoryTier>
```

**Description:**
Parses a string to create an instance of `MemoryTier`. Returns the corresponding variant if the input matches a known tier, otherwise returns `None`.

**Parameters:**
- `s` — The string slice to be parsed.

**Returns:**
An `Option<MemoryTier>` containing the matched enum value or `None` if no match is found.

**Example:**
```rs
let tier = MemoryTier::parse("episodic");
// tier is Some(MemoryTier::Episodic)
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MemoryTier](MemoryTier.md)
- [as_str](as_str.md)
- [MemoryScope](MemoryScope.md)
- [as_str](as_str_2.md)
- [MemoryItem](MemoryItem.md)
- [open_sqlite](open_sqlite.md)
- [ensure_schema](ensure_schema.md)
- [open_db](open_db.md)
<!-- OMEN:SEE_ALSO:END -->
