## unload_instance

**Syntax:**
```rs
pub async fn unload_instance(&self, instance_id: &str) -> Result<()>
```

**Description:**
Sends a request to the LM Studio API to unload a specific model instance. Returns an error if the server responds with a non-success status code.

**Parameters:**
- `instance_id` — The unique identifier of the model instance to be unloaded.

**Returns:**
Result indicating success or failure, containing an error message with the HTTP status and response text on failure.

**Example:**
```rs
// Minimal usage example
let result = lm_client.unload_instance("model-123").await;
if let Err(e) = result {
    eprintln!("Unload failed: {}", e);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [base_url](base_url.md)
- [acquire_gate](acquire_gate.md)
- [Message](Message.md)
- [ApiToolCall](ApiToolCall.md)
- [ApiFunction](ApiFunction.md)
<!-- OMEN:SEE_ALSO:END -->
