## snapshot

**Syntax:**
```rs
pub fn snapshot(&self) -> Vec<Arc<dyn Tool>>
```

**Description:**
Returns an immutable snapshot of all currently registered tools within the catalog.

**Returns:**
A vector containing cloned Arc pointers to the underlying `Tool` trait objects.

**Example:**
```rs
let catalog = ToolCatalog::new();
let list = catalog.snapshot();
for tool in list {
    println!("{}", tool.name());
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpToolCatalog](McpToolCatalog.md)
- [new](new.md)
- [set_tools](set_tools.md)
- [current_version](current_version.md)
- [descriptions](descriptions.md)
<!-- OMEN:SEE_ALSO:END -->
