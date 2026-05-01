## promote_tier

**Syntax:**
```rs
pub fn promote_tier(conn: &Connection, from: MemoryTier, to: MemoryTier) -> Result<usize>
```

**Description:**
Promotes memory items from a source tier to a destination tier by updating the `tier` column in the database. Returns the number of rows that were updated.

**Parameters:**
- `conn` — The active database connection used to execute the update query.
- `from` — The current `MemoryTier` value of the items to be promoted.
- `to` — The target `MemoryTier` value to assign to the items.

**Returns:**
The number of rows modified by the UPDATE statement (or an error if the operation fails).

**Example:**
```rs
// Promote all items from Tier1 to Tier2
let count = promote_tier(&conn, MemoryTier::Tier1, MemoryTier::Tier2)?;
println!("Promoted {} items", count);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MemoryTier](MemoryTier.md)
- [as_str](as_str.md)
- [as_str](as_str_2.md)
- [ensure_schema](ensure_schema.md)
- [parse](parse.md)
- [MemoryScope](MemoryScope.md)
- [MemoryItem](MemoryItem.md)
- [open_sqlite](open_sqlite.md)
<!-- OMEN:SEE_ALSO:END -->
