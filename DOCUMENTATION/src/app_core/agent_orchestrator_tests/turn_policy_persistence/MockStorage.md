## MockStorage

**Syntax:**
```rs
struct MockStorage;
```

**Description:**
A lightweight struct used primarily for simulating persistent storage mechanisms during unit testing of core application logic.

**Example:**
```rs
let mock_storage = MockStorage {};
// Use mock_storage in tests to isolate components from actual database interactions.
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
