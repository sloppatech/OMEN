## load_model

**Syntax:**
```rs
async fn load_model(&self, model_id: &str, context_length: Option<usize>) -> Result<(), DomainError>
```

**Description:**
Loads a specified AI model configuration into the current orchestrator instance using the provided identifier.

**Parameters:**
- `model_id` — The unique string identifier for the model to be loaded.
- `context_length` — An optional integer specifying the desired context window size (in tokens).

**Returns:**
A `Result<(), DomainError>` which returns `Ok(())` upon successful loading, or a `DomainError` if the model cannot be found or initialized.

**Example:**
```rs
match agent_orchestrator.load_model("gpt-4o", Some(2048)).await {
    Ok(_) => println!("Model loaded successfully."),
    Err(e) => eprintln!("Failed to load model: {:?}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [load_model](load_model.md)
- [LlmSnapshot](LlmSnapshot.md)
- [CapturingEpistemicLlm](CapturingEpistemicLlm.md)
- [new](new.md)
- [snapshots](snapshots.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
<!-- OMEN:SEE_ALSO:END -->
