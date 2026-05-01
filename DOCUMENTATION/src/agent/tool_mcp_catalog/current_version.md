## current_version

**Syntax:**
```rs
pub fn current_version(&self) -> usize;
```

**Description:**
Retrieves the current version number stored in the atomic variable using sequential consistency ordering.

**Returns:**
The current version as a `usize`.

**Example:**
```rs
let version = catalog.current_version();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpToolCatalog](McpToolCatalog.md)
- [new](new.md)
- [set_tools](set_tools.md)
- [descriptions](descriptions.md)
- [snapshot](snapshot.md)
<!-- OMEN:SEE_ALSO:END -->
