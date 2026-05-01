## LlmModelInfo

**Syntax:**
```rs
pub struct LlmModelInfo {
    pub id: String,
    /// Number of loaded instances as reported by the provider (0 == not loaded).
    pub loaded_instances: usize,
}
```

**Description:**
Represents metadata for a specific LLM model instance. It stores the unique identifier string and the count of currently active instances; a value of zero in `loaded_instances` indicates that the model is not currently loaded by the provider.

**Example:**
```rs
let info = LlmModelInfo {
    id: "llama-2".to_string(),
    loaded_instances: 0,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DomainError](DomainError.md)
- [fmt](fmt.md)
- [from](from.md)
- [StreamEvent](StreamEvent.md)
- [LlmProvider](LlmProvider.md)
- [StorageRepo](StorageRepo.md)
- [Indexer](Indexer.md)
- [HealthLogRepo](HealthLogRepo.md)
<!-- OMEN:SEE_ALSO:END -->
