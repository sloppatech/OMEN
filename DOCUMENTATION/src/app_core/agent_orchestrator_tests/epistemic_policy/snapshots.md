## snapshots

**Syntax:**
```rs
fn snapshots(&self) -> Vec<LlmSnapshot>
```

**Description:**
Retrieves a clone of the current list of captured LLM snapshots stored within the orchestrator. This method ensures thread safety by accessing the locked internal snapshot collection.

**Parameters:**
- `self` — A reference to the agent orchestrator instance containing the snapshots.

**Returns:**
A vector (`Vec<LlmSnapshot>`) containing copies of all recorded LLM interaction snapshots.

**Example:**
```rs
let current_snapshots = agent_orchestrator.snapshots();
// Process or display the collected snapshots
for snapshot in &current_snapshots {
    println!("Snapshot ID: {:?}", snapshot.id);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LlmSnapshot](LlmSnapshot.md)
- [CapturingEpistemicLlm](CapturingEpistemicLlm.md)
- [new](new.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
<!-- OMEN:SEE_ALSO:END -->
