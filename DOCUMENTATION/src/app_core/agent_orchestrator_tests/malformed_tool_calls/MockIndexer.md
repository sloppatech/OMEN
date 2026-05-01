## MockIndexer

**Syntax:**
```rs
struct MockIndexer;
```

**Description:**
Represents a mock indexing service used for testing purposes within the agent orchestration framework. It provides controlled behavior when testing tool call parsing logic.

**Parameters:**
None

**Returns:**
N/A

**Example:**
```rs
// Used in test setup to simulate an indexer object without actual implementation details
let indexer = MockIndexer {};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockLlmMalformedToolCalls](MockLlmMalformedToolCalls.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
- [load_model](load_model.md)
- [unload_model](unload_model.md)
<!-- OMEN:SEE_ALSO:END -->
