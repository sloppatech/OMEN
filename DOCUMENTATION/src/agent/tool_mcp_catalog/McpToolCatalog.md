## McpToolCatalog

**Syntax:**
```rs
pub struct McpToolCatalog {
    tools: Arc<parking_lot::RwLock<Vec<Arc<dyn Tool>>>>,
    version: Arc<std::sync::atomic::AtomicUsize>,
}
```

**Description:**
Represents a thread-safe registry of available MCP (Model Context Protocol) tools. It provides concurrent read access to the tool list and tracks changes via an atomic version counter.

**Parameters:**
- `tools` — An arc-wrapped, lock-protected vector containing references to registered tool implementations.
- `version` — An arc-wrapped atomic integer that increments whenever the catalog is modified (e.g., tools added or removed).

**Example:**
```rs
// Initialize a new empty catalog
let catalog = McpToolCatalog::new();

// Access tools safely in a multi-threaded context
let tools_guard = catalog.read_tools();
// ... process tools ...
drop(tools_guard);

// Check for changes via versioning
if catalog.get_version() > expected_version {
    // Refresh local cache or reload tools
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [set_tools](set_tools.md)
- [current_version](current_version.md)
- [descriptions](descriptions.md)
- [snapshot](snapshot.md)
<!-- OMEN:SEE_ALSO:END -->
