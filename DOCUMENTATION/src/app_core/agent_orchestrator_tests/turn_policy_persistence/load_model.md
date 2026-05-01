## load_model

**Syntax:**
```rs
async fn load_model(self, model_id: &str, context_length: Option<usize>) -> Result<(), DomainError>
```

**Description:**
Asynchronously loads a specified language model using the provided identifier. It may optionally use a predefined context length for initialization.

**Parameters:**
- `model_id` — The unique string identifier of the model to be loaded.
- `context_length` — An optional value specifying the desired maximum token length (None if standard defaults should be used).

**Returns:**
A `Result` indicating success (`Ok(())`) or a specific domain error (`DomainError`).

**Example:**
```rs
// Load a model named "llama3" with an explicit context window of 4096 tokens.
let result = self.load_model("llama3", Some(4096)).await;

if let Err(e) = result {
    eprintln!("Failed to load model: {}", e);
}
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
