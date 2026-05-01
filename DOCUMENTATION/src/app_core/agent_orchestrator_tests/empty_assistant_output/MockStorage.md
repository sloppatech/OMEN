## MockStorage

**Syntax:**
```rs
struct MockStorage;
```

**Description:**
A placeholder structure used primarily for mocking dependencies that require a concrete storage implementation during unit testing. It provides no actual functionality but allows the codebase to compile and run mock scenarios.

**Parameters:**
N/A

**Returns:**
N/A

**Example:**
```rs
// Use MockStorage as a dependency type when setting up test fixtures.
let storage: MockStorage = MockStorage;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EmptyMode](EmptyMode.md)
- [MockLlmEmptyAssistant](MockLlmEmptyAssistant.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
- [load_model](load_model.md)
<!-- OMEN:SEE_ALSO:END -->
