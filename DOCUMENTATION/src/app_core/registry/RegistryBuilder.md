## RegistryBuilder

**Syntax:**
```rs
pub struct RegistryBuilder {
    event_bus: Arc<EventBus>,
    llm: Option<Arc<dyn LlmProvider>>,
    storage: Option<Arc<dyn StorageRepo>>,
    indexer: Option<Arc<dyn Indexer>>,
    tools: Option<Arc<ToolRegistry>>,
    health_logs: Option<Arc<dyn HealthLogRepo>>,
    security: Option<SecurityConfig>,
    config: Option<Config>,
}
```

**Description:**
A configuration holder struct used to assemble and validate dependencies required for initializing the application registry. It encapsulates optional services such as LLM providers, storage repositories, and indexing capabilities alongside core security and application configurations.

**Parameters:**
- `event_bus` — The central eventing mechanism shared by all components.
- `llm` — Optional Large Language Model provider implementation.
- `storage` — Optional persistent data repository abstraction.
- `indexer` — Optional component responsible for indexing operations.
- `tools` — Optional registry containing available tools and their capabilities.
- `health_logs` — Optional repository for storing health diagnostic logs.
- `security` — Optional security configuration settings for the application.
- `config` — Optional general application configuration parameters.

**Returns:**
This symbol represents a struct definition and does not return a value directly; it is intended to be instantiated via a constructor method (e.g., `new()` or `build()`) which typically returns a constructed instance or an initialized registry.

**Example:**
```rs
let builder = RegistryBuilder {
    event_bus: Arc::new(EventBus::default()),
    llm: Some(Arc::new(DefaultLlmProvider)),
    storage: None,
    indexer: None,
    tools: None,
    health_logs: None,
    security: None,
    config: None,
};

let registry = builder.build()?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [llm](llm.md)
- [storage](storage.md)
- [indexer](indexer.md)
- [tools](tools.md)
- [health_logs](health_logs.md)
- [security](security.md)
- [config](config.md)
- [CapabilityRegistry](CapabilityRegistry.md)
<!-- OMEN:SEE_ALSO:END -->
