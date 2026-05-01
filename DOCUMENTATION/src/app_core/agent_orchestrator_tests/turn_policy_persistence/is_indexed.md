## is_indexed

**Syntax:**
```rs
fn is_indexed(&self) -> bool
```

**Description:**
Checks if the current instance is indexed; currently always returns true.

**Parameters:**
- `&self` — A reference to the struct instance calling the method.

**Returns:**
A boolean value indicating whether the object is considered indexed.

**Example:**
```rs
let result = agent_orchestrator_instance.is_indexed(); // result will be true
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
