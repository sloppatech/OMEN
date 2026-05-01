## NoopStorage

**Syntax:**
```rs
pub struct NoopStorage;
```

**Description:**
A unit struct used as a placeholder storage implementation that performs no actual operations or state changes. It is utilized in test scenarios to satisfy trait bounds where no data persistence or management logic is required.

**Example:**
```rs
let storage: NoopStorage = NoopStorage;
// Usage implies no side effects or stored data.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockLlmStop](MockLlmStop.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
- [load_model](load_model.md)
- [unload_model](unload_model.md)
<!-- OMEN:SEE_ALSO:END -->
