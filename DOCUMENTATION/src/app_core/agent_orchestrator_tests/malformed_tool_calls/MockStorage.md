## MockStorage

**Syntax:**
```rs
struct MockStorage;
```

**Description:**
A lightweight placeholder structure used for mocking data storage interactions in tests, preventing actual file or database access.

**Example:**
```rs
let mock_storage = MockStorage {};
// Use the struct instance to pass into components being tested.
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
