## MemoryTier

**Syntax:**
```rs
pub enum MemoryTier {
    Working,
    Episodic,
    Factual,
}
```

**Description:**
Defines the three distinct categories of memory storage types available in the system. These tiers categorize data based on its temporal relevance and permanence.

**Parameters:**
None (Enum definition).

**Example:**
```rs
let current_layer = MemoryTier::Factual;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [as_str](as_str.md)
- [parse](parse.md)
- [MemoryScope](MemoryScope.md)
- [as_str](as_str_2.md)
- [MemoryItem](MemoryItem.md)
- [open_sqlite](open_sqlite.md)
- [ensure_schema](ensure_schema.md)
- [open_db](open_db.md)
<!-- OMEN:SEE_ALSO:END -->
