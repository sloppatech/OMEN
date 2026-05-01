## MockIndexer

**Syntax:**
```rs
struct MockIndexer;
```

**Description:**
A lightweight mock structure used during unit testing to simulate the behavior of a real indexer component without requiring actual persistence or complex setup. This allows for isolated testing of logic that depends on indexing services.

**Example:**
```rs
// Setup and use in a test case
let mock = MockIndexer {};
// ... assert against the mock's expected state/behavior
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
