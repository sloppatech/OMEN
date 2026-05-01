## NoopIndexer

**Syntax:**
```rs
struct NoopIndexer;
```

**Description:**
A unit struct used as a placeholder implementation for indexer interfaces in testing scenarios. It satisfies type requirements without executing any indexing logic (No-Op pattern).

**Example:**
```rs
// Usage as a concrete type in tests
let noop: NoopIndexer = NoopIndexer;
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
