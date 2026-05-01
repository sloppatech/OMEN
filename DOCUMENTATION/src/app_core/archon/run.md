## run

**Syntax:**
```rs
pub async fn run(self: Arc<Self>)
```

**Description:**  
Initializes the Archon manager by spawning an event-loop that receives events from the registry, applies them to the shared state, logs audit trails, and dispatches reactive commands based on event type. It coalesces state-sync notifications to avoid UI thrash during bursts of streaming or tool activity.

**Parameters:**
- `self` — The Archon instance (`Arc<Self>`), providing access to the registry, state, audit logger, command bus, and event bus.

**Returns:**  
This function does not return a value; it runs indefinitely as an async task.

**Example:**
```rs
// Start the Archon manager in a detached task
let archon = Arc::new(Archon { /* ... */ });
tokio::spawn(archon.run());
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [command_bus](command_bus.md)
- [ArchonManager](ArchonManager.md)
- [set_vectordb](set_vectordb.md)
- [dispatch](dispatch.md)
- [storage](storage.md)
<!-- OMEN:SEE_ALSO:END -->
