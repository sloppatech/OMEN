## add_item

**Syntax:**
```rs
pub fn add_item(conn: &Connection, tier: MemoryTier, content: &str, tags: &[String]) -> Result<String>
```

**Description:**
Creates a new memory item in the database with a unique UUID and timestamp. Performs best-effort indexing for full-text search functionality.

**Parameters:**
- `conn` — Database connection reference.
- `tier` — Classification tier of the memory item.
- `content` — Text content to store.
- `tags` — Slice of string tags associated with the item.

**Returns:**
The unique identifier (UUID) generated for the new item on success.

**Example:**
```rs
let id = add_item(&conn, MemoryTier::Personal, "Meeting notes", &vec!["work".to_string()])?;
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
