## build

**Syntax:**
```rs
pub fn build(self) -> CapabilityRegistry
```

**Description:**
Consumes the builder instance to validate that all required components are present and constructs a fully initialized `CapabilityRegistry`. It wraps the collected dependencies into a shared `CommandBus` before assembling the final registry structure.

**Parameters:**
None (takes ownership of `self`).

**Returns:**
A `CapabilityRegistry` containing the validated LLM, storage, indexer, tools, health logs, security configuration, and event bus, along with a new `CommandBus` instance that aggregates these services.

**Example:**
```rs
let registry = builder.build()?;
// 'registry' is now ready for use with all services initialized.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CapabilityRegistry](CapabilityRegistry.md)
- [llm](llm.md)
- [storage](storage.md)
- [indexer](indexer.md)
- [tools](tools.md)
- [health_logs](health_logs.md)
- [security](security.md)
- [config](config.md)
<!-- OMEN:SEE_ALSO:END -->
