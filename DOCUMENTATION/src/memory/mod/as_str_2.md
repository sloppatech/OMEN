## as_str

**Syntax:**
```rs
pub fn as_str(self) -> &'static str;
```

**Description:**
Converts the `MemoryScope` instance into its corresponding string representation. Returns `"global"` for global scope or `"project"` for project scope.

**Parameters:**
None (takes ownership of `self`).

**Returns:**
A static string slice (`&'static str`) representing the name of the memory scope.

**Example:**
```rs
let scope = MemoryScope::Project;
let name: &str = scope.as_str(); // name is "project"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [as_str](as_str.md)
- [MemoryScope](MemoryScope.md)
- [MemoryTier](MemoryTier.md)
- [parse](parse.md)
- [MemoryItem](MemoryItem.md)
- [open_sqlite](open_sqlite.md)
- [ensure_schema](ensure_schema.md)
- [open_db](open_db.md)
<!-- OMEN:SEE_ALSO:END -->
