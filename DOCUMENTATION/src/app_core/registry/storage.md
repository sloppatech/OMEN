## storage

**Syntax:**
```rs
pub fn storage(mut self, storage: Arc<dyn StorageRepo>) -> Self;
```

**Description:**
Sets the internal `storage` repository for the builder instance and returns the modified instance to allow method chaining.

**Parameters:**
- `self` — The mutable builder instance (`Self`).
- `storage` — An arc-wrapped implementation of the `StorageRepo` trait to be used as the data store.

**Returns:**
The updated builder instance with the new storage value assigned, enabling further configuration calls.

**Example:**
```rs
// Usage example chaining the method
let registry = RegistryBuilder::new()
    .storage(my_storage_repo)
    .build();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CapabilityRegistry](CapabilityRegistry.md)
- [builder](builder.md)
- [RegistryBuilder](RegistryBuilder.md)
- [llm](llm.md)
- [indexer](indexer.md)
- [tools](tools.md)
- [health_logs](health_logs.md)
- [security](security.md)
<!-- OMEN:SEE_ALSO:END -->
