## list_model_inventory

**Syntax:**
```rs
async fn list_model_inventory(&self) -> Result<Vec<LlmModelInfo>, DomainError>
```

**Description:**
Returns a vector containing the current model inventory state, including the ID of the last loaded model and the count of active instances. The instance count is determined by whether the internal reflection flag matches the atomic load status.

**Parameters:**
- None (Method receiver `self` only).

**Returns:**
A `Result` containing a `Vec<LlmModelInfo>` on success, or a `DomainError` if the operation fails. Each `LlmModelInfo` entry contains the model ID and the number of loaded instances (0 or 1).

**Example:**
```rs
// Minimal usage example
let inventory = app_core.list_model_inventory().await?;
for model in inventory {
    println!("Model: {}, Instances: {}", model.id, model.loaded_instances);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockHealthLogs](MockHealthLogs.md)
- [tail_audit_log](tail_audit_log.md)
- [MockLlm](MockLlm.md)
- [list_models](list_models.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
- [load_model](load_model.md)
<!-- OMEN:SEE_ALSO:END -->
