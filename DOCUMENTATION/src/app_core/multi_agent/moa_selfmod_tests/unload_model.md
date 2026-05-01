## unload_model

**Syntax:**
```rs
async fn unload_model(&self, model_id: &str) -> Result<(), DomainError>
```

**Description:**
Asynchronously unloads a specified model from the agent core. Returns an error if the operation fails during execution.

**Parameters:**
- `model_id` — The unique identifier of the model to unload.

**Returns:**
A Result indicating success (`Ok`) or failure wrapped in a `DomainError`.

**Example:**
```rs
// Unload a specific model and handle potential errors
self.unload_model("model_123").await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockLlm](MockLlm.md)
- [new](new.md)
- [sampling_temperature](sampling_temperature.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_with_sampling](chat_complete_with_sampling.md)
- [chat_complete_stream](chat_complete_stream.md)
<!-- OMEN:SEE_ALSO:END -->
