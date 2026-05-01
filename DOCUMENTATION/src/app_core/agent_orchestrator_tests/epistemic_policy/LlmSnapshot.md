## LlmSnapshot

**Syntax:**
```rs
struct LlmSnapshot {
    has_epistemic_policy_prompt: bool,
}
```

**Description:**
A lightweight data structure used to capture key state information regarding an LLM interaction for testing purposes. It tracks whether the epistemic policy prompt was included in the conversation history.

**Parameters:**
(Structs do not have parameters.)

**Returns:**
N/A (This is a data structure, not a function.)

**Example:**
```rs
let snapshot = LlmSnapshot { 
    has_epistemic_policy_prompt: true 
};
// Check the state of the captured prompt flag
if snapshot.has_epistemic_policy_prompt { /* ... */ }
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CapturingEpistemicLlm](CapturingEpistemicLlm.md)
- [new](new.md)
- [snapshots](snapshots.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
<!-- OMEN:SEE_ALSO:END -->
