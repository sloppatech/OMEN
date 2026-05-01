## unload_model

**Syntax:**
```rs
pub async fn unload_model(&self, model_id: &str) -> Result<()>
```

**Description:**
Unloads a specified LLM model from LM Studio by resolving its ID to loaded instances and terminating them. If no active instances are found, it falls back to sending a legacy API request assuming the server supports direct model unloading.

**Parameters:**
- `model_id` — The unique identifier of the model instance or name to be unloaded.

**Returns:**
`Result<()>` — Indicates success if the model and its instances were unloaded; returns an error if listing models fails, all unload attempts fail, or the legacy API request receives a non-success status code.

**Example:**
```rs
// Unload a specific model by ID
client.unload_model("my-llm-model-v1").await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [base_url](base_url.md)
- [list_models_full](list_models_full.md)
- [unload_instance](unload_instance.md)
- [unload_model](unload_model_2.md)
- [Message](Message.md)
- [ApiToolCall](ApiToolCall.md)
- [ApiFunction](ApiFunction.md)
<!-- OMEN:SEE_ALSO:END -->
