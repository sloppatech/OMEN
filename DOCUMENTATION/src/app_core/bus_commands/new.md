## new

**Syntax:**
```rs
pub fn new(
    llm: Arc<dyn LlmProvider>,
    storage: Arc<dyn StorageRepo>,
    indexer: Arc<dyn Indexer>,
    tools: Arc<ToolRegistry>,
    health_logs: Arc<dyn HealthLogRepo>,
    security: SecurityConfig,
    config: Config,
    event_bus: Arc<EventBus>,
) -> Self;
```

**Description:**
Constructs and initializes a new BusCommands instance with the provided service dependencies. Wraps mutable configuration and state in thread-safe primitives to ensure concurrent access safety within an async runtime.

**Parameters:**
- `llm` — Asynchronous LLM provider dependency for model interactions
- `storage` — Persistent storage repository for data operations
- `indexer` — Search indexing service for content retrieval
- `tools` — Registry containing available tools and capabilities
- `health_logs` — Health monitoring log repository for diagnostics
- `security` — Static security configuration settings
- `config` — Application-wide configuration settings
- `event_bus` — Central event dispatching system for inter-component communication

**Returns:**
Initialized BusCommands instance ready to manage command execution and orchestration.

**Example:**
```rs
let bus = BusCommands::new(llm, storage, indexer, tools, health_logs, security, config, event_bus);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [tools](tools.md)
- [CommandBus](CommandBus.md)
- [execute_tool_call](execute_tool_call.md)
- [set_session](set_session.md)
- [set_llm_model](set_llm_model.md)
<!-- OMEN:SEE_ALSO:END -->
