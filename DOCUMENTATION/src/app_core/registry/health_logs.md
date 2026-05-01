## health_logs

**Syntax:**
```rs
pub fn health_logs(mut self, health_logs: Arc<dyn HealthLogRepo>) -> Self;
```

**Description:**
Sets the `health_logs` repository on a registry instance and returns the modified instance for method chaining. This allows configuring logging capabilities within the application core.

**Parameters:**
- `self` — The registry instance being configured (passed by value).
- `health_logs` — An `Arc<dyn HealthLogRepo>` that provides the implementation for health logging operations.

**Returns:**
The updated registry instance (`Self`) to enable fluent configuration syntax.

**Example:**
```rs
// Configuring a registry with a custom health log repo
let registry = Registry::new()
    .health_logs(my_health_log_repo);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CapabilityRegistry](CapabilityRegistry.md)
- [builder](builder.md)
- [RegistryBuilder](RegistryBuilder.md)
- [llm](llm.md)
- [storage](storage.md)
- [indexer](indexer.md)
- [tools](tools.md)
- [security](security.md)
<!-- OMEN:SEE_ALSO:END -->
