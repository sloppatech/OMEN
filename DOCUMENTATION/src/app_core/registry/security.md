## security

**Syntax:**
```rs
pub fn security(mut self, security: SecurityConfig) -> Self;
```

**Description:**
Sets the `SecurityConfig` within the builder instance and returns the modified instance for method chaining.

**Parameters:**
- `security` — The `SecurityConfig` value to assign to the internal state.

**Returns:**
The updated builder instance (`Self`) allowing further configuration calls.

**Example:**
```rs
let config = RegistryBuilder::new()
    .security(my_security_config)
    .build();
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
- [health_logs](health_logs.md)
<!-- OMEN:SEE_ALSO:END -->
