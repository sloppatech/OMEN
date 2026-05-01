## CapabilityRegistry

**Syntax:**
```rs
pub struct CapabilityRegistry {
    pub llm: Arc<dyn LlmProvider>,
    pub storage: Arc<dyn StorageRepo>,
    pub indexer: Arc<dyn Indexer>,
    pub tools: Arc<ToolRegistry>,
    pub health_logs: Arc<dyn HealthLogRepo>,
    pub event_bus: Arc<EventBus>,
    pub command_bus: Arc<CommandBus>,
}
```

**Description:**
The `CapabilityRegistry` aggregates the core application services into a single struct, providing thread-safe access to LLM providers, storage, indexing, tools, and messaging buses.

**Parameters:**
- None (Struct definition).

**Example:**
```rs
// Minimal usage example
let registry = CapabilityRegistry {
    llm: Arc::new(MyLlmProvider),
    storage: Arc::new(MyStorageRepo),
    indexer: Arc::new(MyIndexer),
    tools: Arc::new(ToolRegistry::new()),
    health_logs: Arc::new(MyHealthLogRepo),
    event_bus: Arc::new(EventBus::default()),
    command_bus: Arc::new(CommandBus::default()),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [llm](llm.md)
- [storage](storage.md)
- [indexer](indexer.md)
- [tools](tools.md)
- [health_logs](health_logs.md)
- [builder](builder.md)
- [RegistryBuilder](RegistryBuilder.md)
- [security](security.md)
<!-- OMEN:SEE_ALSO:END -->
