## unload_model

**Syntax:**
```rs
async fn unload_model(&self, model_id: &str) -> Result<(), DomainError>
```

**Description:**
Asynchronously unloads a specific LLM model identified by the provided ID. It wraps the underlying operation errors into a `DomainError::Fatal` type for consistent error handling.

**Parameters:**
- `model_id` — The unique identifier string of the model to be unloaded.

**Returns:**
- `Result<(), DomainError>` — Returns `Ok(())` on successful unloading, or a `Fatal` error if the operation fails.

**Example:**
```rs
// Minimal usage example
let result = lm_studio.unload_model("my-model-v1").await;
match result {
    Ok(_) => println!("Model unloaded successfully."),
    Err(e) => eprintln!("Failed to unload model: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [unload_model](unload_model.md)
- [Message](Message.md)
- [ApiToolCall](ApiToolCall.md)
- [ApiFunction](ApiFunction.md)
<!-- OMEN:SEE_ALSO:END -->
