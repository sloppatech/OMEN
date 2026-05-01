## handle_unload_model

**Syntax:**
```rs
pub(super) async fn handle_unload_model(&self, model_id: String) -> Result<(), DomainError>
```

**Description:**
Asynchronously unloads a specified model from the LLM engine and broadcasts the unloading event to the system bus. If the underlying engine does not support model management, a system notice is issued.

**Parameters:**
- `model_id` — The unique string identifier of the model to be unloaded.

**Returns:**
Returns `Ok(())` upon successful unloading or event publication; otherwise, returns a `DomainError` if the LLM fails to process the unload request.

**Example:**
```rs
// Unload a specific model by ID
let result = model_command_handler.handle_unload_model("gpt-4".to_string()).await;

if let Err(e) = result {
    log::error!("Failed to unload model: {:?}", e);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_load_model](handle_load_model.md)
- [handle_refresh_models](handle_refresh_models.md)
<!-- OMEN:SEE_ALSO:END -->
