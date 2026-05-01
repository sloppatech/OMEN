## new

**Syntax:**
```rs
pub fn new(registry: Arc<CapabilityRegistry>, health_log_dir: std::path::PathBuf) -> Self
```

**Description:**
Constructs and initializes a new `Archon` instance with the provided capability registry and audit log directory. It sets up internal state management, an audit logger pointing to a specific JSONL file, and leaves the vector database initialized as empty.

**Parameters:**
- `registry` — An Arc-wrapped reference to the `CapabilityRegistry` used for managing capabilities within this instance.
- `health_log_dir` — A path buffer indicating the directory where the `audit.jsonl` log file will be created.

**Returns:**
A new `Archon` struct instance configured with the specified dependencies and initialized default state.

**Example:**
```rs
let registry = Arc::new(CapabilityRegistry::default());
let log_dir = std::path::PathBuf::from("/var/log/archon");
let archon = Archon::new(registry, log_dir);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ArchonManager](ArchonManager.md)
- [set_vectordb](set_vectordb.md)
- [run](run.md)
- [dispatch](dispatch.md)
- [storage](storage.md)
- [command_bus](command_bus.md)
<!-- OMEN:SEE_ALSO:END -->
