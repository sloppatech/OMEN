## new

**Syntax:**
```rs
fn new(plans: Vec<ResponsePlan>) -> Self
```

**Description:**
Creates a new instance of the structure, initializing it with a set of predefined response plans and an empty log for recorded calls.

**Parameters:**
- `plans` — A vector containing all initial response plans to be used by the orchestrator.

**Example:**
```rs
let orchestrator = MyStruct::new(vec![plan1, plan2]);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ResponsePlan](ResponsePlan.md)
- [CallSnapshot](CallSnapshot.md)
- [CapturingLlm](CapturingLlm.md)
- [snapshots](snapshots.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
<!-- OMEN:SEE_ALSO:END -->
