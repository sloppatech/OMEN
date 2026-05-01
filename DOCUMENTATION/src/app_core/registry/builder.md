## builder

**Syntax:**
```rs
pub fn builder(event_bus: Arc<EventBus>) -> RegistryBuilder
```

**Description:**
Creates and initializes a new `RegistryBuilder` instance with the provided event bus, setting all optional component fields to `None`.

**Parameters:**
- `event_bus` — The shared `EventBus` reference used for communication within the registry.

**Returns:**
A fully constructed `RegistryBuilder` ready for further configuration of LLM, storage, indexer, tools, and other components.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [RegistryBuilder](RegistryBuilder.md)
- [llm](llm.md)
- [storage](storage.md)
- [indexer](indexer.md)
- [tools](tools.md)
- [health_logs](health_logs.md)
- [security](security.md)
- [config](config.md)
<!-- OMEN:SEE_ALSO:END -->
