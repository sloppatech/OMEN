## indexer

**Syntax:**
```rs
pub fn indexer(self, indexer: Arc<dyn Indexer>) -> Self
```

**Description:**
Sets the `Indexer` instance within the builder to be used by the registry and returns the modified builder for chaining.

**Parameters:**
- `indexer` — The `Arc<dyn Indexer>` implementation to associate with this configuration.

**Returns:**
The modified builder instance (`Self`) to allow method chaining.

**Example:**
```rs
let registry = Registry::new()
    .indexer(Arc::new(MyIndexer::default()))
    .build();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CapabilityRegistry](CapabilityRegistry.md)
- [builder](builder.md)
- [RegistryBuilder](RegistryBuilder.md)
- [llm](llm.md)
- [storage](storage.md)
- [tools](tools.md)
- [health_logs](health_logs.md)
- [security](security.md)
<!-- OMEN:SEE_ALSO:END -->
