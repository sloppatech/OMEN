## MockStorage

**Syntax:**
```rs
struct MockStorage;
```

**Description:**
A unit struct used within agent orchestrator tests to simulate storage behavior without external dependencies or side effects.

**Example:**
```rs
let storage = MockStorage;
// Used as a mock implementation in test scenarios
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
