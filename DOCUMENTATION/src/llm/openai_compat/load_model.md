## load_model

**Syntax:**
```rs
pub async fn load_model(&self, model_id: &str) -> Result<()>
```

**Description:**
Initiates an asynchronous request to the LM Studio API to load a specified language model. It enforces concurrency limits via a gate, sends the model ID and context length in the request body, and returns an error if the server response is not successful.

**Parameters:**
- `model_id` — The unique identifier of the model to be loaded on the LM Studio server.

**Returns:**
Ok(()) if the model loading request was accepted by the server; otherwise returns a formatted Error describing the failure (status code and response text).

**Example:**
```rs
// Load a specific model with default context settings from the client's config
if let Err(e) = client.load_model("llama-3-8b").await {
    eprintln!("Failed to load model: {}", e);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [base_url](base_url.md)
- [acquire_gate](acquire_gate.md)
- [load_model](load_model_2.md)
- [Message](Message.md)
- [ApiToolCall](ApiToolCall.md)
- [ApiFunction](ApiFunction.md)
<!-- OMEN:SEE_ALSO:END -->
