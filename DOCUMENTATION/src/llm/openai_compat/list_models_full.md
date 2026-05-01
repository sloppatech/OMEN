## list_models_full

**Syntax:**
```rs
pub async fn list_models_full(&self) -> Result<Vec<Model>>
```

**Description:**
Asynchronously retrieves a comprehensive list of available models by querying the LM Studio API. It attempts both `/api/v1/models` and `/v1/models` endpoints, prioritizing the first successful response or returning an error if both fail.

**Parameters:**
- None (uses `self` for client state).

**Returns:**
A vector containing all discovered models (`Vec<Model>`), handling fallback logic between API versions to ensure maximum compatibility.

**Example:**
```rs
let models = lm_instance.list_models_full().await?;
println!("Found {} models", models.len());
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [base_url](base_url.md)
- [acquire_gate](acquire_gate.md)
- [Message](Message.md)
- [ApiToolCall](ApiToolCall.md)
- [ApiFunction](ApiFunction.md)
<!-- OMEN:SEE_ALSO:END -->
