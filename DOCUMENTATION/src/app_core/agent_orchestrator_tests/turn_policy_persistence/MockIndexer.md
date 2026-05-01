## MockIndexer

**Syntax:**
```rs
struct MockIndexer;
```

**Description:**
A placeholder or mock implementation used primarily for testing purposes, simulating indexing functionality without requiring actual persistence logic.

**Parameters:**
None

**Returns:**
N/A

**Example:**
```rs
// Used in test setup to provide a mock object for components expecting an indexer interface.
let indexer: MockIndexer = MockIndexer;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ResponsePlan](ResponsePlan.md)
- [CallSnapshot](CallSnapshot.md)
- [CapturingLlm](CapturingLlm.md)
- [new](new.md)
- [snapshots](snapshots.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
<!-- OMEN:SEE_ALSO:END -->
