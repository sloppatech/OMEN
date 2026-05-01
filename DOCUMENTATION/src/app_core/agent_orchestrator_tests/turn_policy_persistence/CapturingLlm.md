## CapturingLlm

**Syntax:**
```rs
struct CapturingLlm {
    plans: Vec<ResponsePlan>,
    calls: Arc<Mutex<Vec<CallSnapshot>>>,
}
```

**Description:**
A container structure used in testing to store and manage the history of LLM interactions, including generated response plans and executed call snapshots.

**Parameters:**
(None)

**Returns:**
N/A (Structure definition)

**Example:**
```rs
// Initialize a new CapturingLlm instance for test tracking
let capturing_llm = CapturingLlm {
    plans: Vec::new(),
    calls: Arc::new(Mutex::new(Vec::new())),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ResponsePlan](ResponsePlan.md)
- [CallSnapshot](CallSnapshot.md)
- [new](new.md)
- [snapshots](snapshots.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
<!-- OMEN:SEE_ALSO:END -->
