## MockStorage

**Syntax:**
```rs
struct MockStorage;
```

**Description:**
A lightweight placeholder structure used primarily in unit tests to simulate persistent storage interactions without requiring actual database connections or file system access. It allows testing components that depend on storage abstractions in isolation.

**Parameters:**


**Returns:**



**Example:**
```rs
// Initialize and use MockStorage in a test setup
let mock_storage = MockStorage;
// ... pass mock_storage to the component under test
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LlmSnapshot](LlmSnapshot.md)
- [CapturingEpistemicLlm](CapturingEpistemicLlm.md)
- [new](new.md)
- [snapshots](snapshots.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
<!-- OMEN:SEE_ALSO:END -->
