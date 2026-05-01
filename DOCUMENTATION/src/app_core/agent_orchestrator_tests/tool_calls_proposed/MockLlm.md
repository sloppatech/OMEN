## MockLlm

**Syntax:**
```rs
pub struct MockLlm { }
```

**Description:**
A placeholder structure used in tests to simulate an LLM implementation. It represents a mock object for the `AgentOrchestrator` tool call proposal logic.

**Parameters:**
None

**Returns:**
N/A (Structure declaration only)

**Example:**
```rs
// Usage within test setup or as a type argument
let _mock: MockLlm = MockLlm; 
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
- [load_model](load_model.md)
- [unload_model](unload_model.md)
- [MockStorage](MockStorage.md)
<!-- OMEN:SEE_ALSO:END -->
