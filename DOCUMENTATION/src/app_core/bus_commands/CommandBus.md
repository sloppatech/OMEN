## CommandBus

**Syntax:**
```rs
pub struct CommandBus {
    llm: Arc<dyn LlmProvider>,
    storage: Arc<dyn StorageRepo>,
    indexer: Arc<dyn Indexer>,
    tools: Arc<ToolRegistry>,
    health_logs: Arc<dyn HealthLogRepo>,
    security: TokioRwLock<SecurityConfig>,
    config: TokioRwLock<Config>,
    event_bus: Arc<EventBus>,
    session: TokioMutex<Option<Arc<TokioMutex<Session>>>>,
    model_op: TokioMutex<Option<String>>,
    tool_batches: TokioMutex<HashMap<String, ToolBatch>>,
}
```

**Description:**
The `CommandBus` struct serves as the central coordination hub for application logic, aggregating dependencies for AI processing, data persistence, and security. It manages thread-safe access to shared resources such as configuration, active sessions, and tool execution batches using synchronization primitives like `Mutex` and `RwLock`.

**Parameters:**
- None (This is a composite struct definition).

**Returns:**
N/A (Struct definition; instantiation requires constructing the fields individually or via a factory method not shown here).

**Example:**
```rs
// Conceptual usage: Accessing protected configuration within an async context
use tokio::sync::{RwLock, Mutex};
use std::sync::Arc;

async fn read_command_config(bus: Arc<CommandBus>) {
    let guard = bus.config.read().await;
    // Access guard.config...
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [tools](tools.md)
- [execute_tool_call](execute_tool_call.md)
- [new](new.md)
- [set_session](set_session.md)
- [set_llm_model](set_llm_model.md)
<!-- OMEN:SEE_ALSO:END -->
