## MockIndexer

**Syntax:**
```rs
struct MockIndexer;
```

**Description:**
A placeholder marker struct used in test scenarios to represent a mock indexer implementation for dependency injection.

**Parameters:**
None.

**Returns:**
N/A (Struct definition only).

**Example:**
```rs
let mock = MockIndexer;
// Use 'mock' where an Indexer trait is expected in unit tests
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockLlm](MockLlm.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
- [load_model](load_model.md)
- [unload_model](unload_model.md)
<!-- OMEN:SEE_ALSO:END -->
