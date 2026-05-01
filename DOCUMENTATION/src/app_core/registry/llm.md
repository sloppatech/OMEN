## llm

**Syntax:**
```rs
pub fn llm(mut self, llm: Arc<dyn LlmProvider>) -> Self
```

**Description:**
Configures the registry builder with a specific LLM provider implementation within the fluent interface pattern.

**Parameters:**
- `llm` — The `Arc`-wrapped instance implementing the `LlmProvider` trait to be used by the registry.

**Returns:**
The modified builder instance (`Self`) to allow further configuration chaining.

**Example:**
```rs
registry = registry.llm(Arc::new(FakeLlm));
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CapabilityRegistry](CapabilityRegistry.md)
- [builder](builder.md)
- [RegistryBuilder](RegistryBuilder.md)
- [storage](storage.md)
- [indexer](indexer.md)
- [tools](tools.md)
- [health_logs](health_logs.md)
- [security](security.md)
<!-- OMEN:SEE_ALSO:END -->
