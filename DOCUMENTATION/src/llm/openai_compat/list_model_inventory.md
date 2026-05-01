## list_model_inventory

**Syntax:**
```rs
async fn list_model_inventory(&self) -> Result<Vec<crate::app_core::interfaces::LlmModelInfo>, DomainError>
```

**Description:**
Retrieves the inventory of available models from the LM Studio client and transforms them into a simplified list of `LlmModelInfo` objects containing only the model ID and instance count.

**Parameters:**
- None

**Returns:**
A vector of `LlmModelInfo` structs, where each struct contains the unique identifier (`id`) of the model and the number of currently loaded instances (`loaded_instances`). Returns a `DomainError::Fatal` if the underlying client request fails.

**Example:**
```rs
// Minimal usage example within an async context
let inventory = lm_client.list_model_inventory().await?;
for model in &inventory {
    println!("Model: {} (Instances: {})", model.id, model.loaded_instances);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [OpenAiCompatClient](OpenAiCompatClient.md)
- [list_models_full](list_models_full.md)
- [Message](Message.md)
- [ApiToolCall](ApiToolCall.md)
- [ApiFunction](ApiFunction.md)
<!-- OMEN:SEE_ALSO:END -->
