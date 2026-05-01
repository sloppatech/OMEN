## snapshots

**Syntax:**
```rs
snapshots() -> Vec<CallSnapshot>
```

**Description:**
Retrieves a read-only copy of all recorded call snapshots from the internal history. This method ensures that external inspection does not mutate the agent's call log state.

**Returns:**
A `Vec<CallSnapshot>` containing a list of every call event captured by the orchestrator.

**Example:**
```rs
let snapshot_list = orchestrator.snapshots();
println!("Total calls recorded: {}", snapshot_list.len());
// Accessing the first call's details
if let Some(first_call) = snapshot_list.get(0) {
    // Process first_call
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CallSnapshot](CallSnapshot.md)
- [ResponsePlan](ResponsePlan.md)
- [CapturingLlm](CapturingLlm.md)
- [new](new.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
<!-- OMEN:SEE_ALSO:END -->
