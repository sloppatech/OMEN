## ArchonManager

**Syntax:**
```rs
pub struct ArchonManager {
    pub registry: Arc<CapabilityRegistry>,
    pub state: Arc<Mutex<ArchonState>>,
    pub audit: AuditLogger,
    pub vectordb: Option<Arc<VectorDb>>,
}
```

**Description:**
The `ArchonManager` serves as the central coordinator for Archon capabilities, holding references to the capability registry, protected application state, and optional vector database. It aggregates core services required for managing operations, auditing actions, and maintaining secure state access via mutex locking.

**Parameters:**
None (Struct definition).

**Example:**
```rs
// Minimal usage example showing instantiation context
let manager = ArchonManager {
    registry: Arc::new(CapabilityRegistry::default()),
    state: Arc::new(Mutex::new(ArchonState::init())),
    audit: AuditLogger::new(),
    vectordb: None, // Optional dependency
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [set_vectordb](set_vectordb.md)
- [run](run.md)
- [dispatch](dispatch.md)
- [storage](storage.md)
- [command_bus](command_bus.md)
<!-- OMEN:SEE_ALSO:END -->
