## search_text

**Syntax:**
```rs
pub fn search_text(conn: &Connection, query: &str, tiers: &[MemoryTier], limit: usize) -> Result<Vec<MemoryItem>>
```

**Description:**
Searches the `memory_items` table for entries matching a text query within their content or tags, filtered by specific memory tiers. It ensures the database schema is up to date and returns results ordered by creation time.

**Parameters:**
- `conn` — A reference to the SQLite `Connection` used for executing queries.
- `query` — The search string; matches are performed using a case-insensitive LIKE operator (`%query%`).
- `tiers` — A slice of `MemoryTier` values used to filter results (e.g., only "Semantic" or "Episodic" memories).
- `limit` — The maximum number of results to return, automatically clamped between 1 and 50.

**Returns:**
A `Result` containing a vector of `MemoryItem`s that match the search criteria and tier constraints, or an error if the query fails or schema is missing.

**Example:**
```rs
let items = search_text(
    &conn, 
    "rust programming", 
    &[MemoryTier::Semantic], 
    10
)?;
// Returns up to 10 Semantic memories containing "rust programming"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MemoryTier](MemoryTier.md)
- [as_str](as_str.md)
- [parse](parse.md)
- [as_str](as_str_2.md)
- [MemoryItem](MemoryItem.md)
- [ensure_schema](ensure_schema.md)
- [MemoryScope](MemoryScope.md)
- [open_sqlite](open_sqlite.md)
<!-- OMEN:SEE_ALSO:END -->
