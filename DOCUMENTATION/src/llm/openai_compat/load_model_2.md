## load_model

**Syntax:**
```rs
async fn load_model(&self, model_id: &str, context_length: Option<usize>) -> Result<(), DomainError>
```

**Description:**
Loads an LLM model specified by `model_id`, optionally configuring the maximum context length. If a context length is provided, it delegates to the specific overload; otherwise, it loads the default configuration.

**Parameters:**
- `model_id` — The identifier of the model to load.
- `context_length` — An optional parameter specifying the maximum sequence length for the context window.

**Returns:**
`Result<(), DomainError>` — Returns `Ok(())` on successful loading, or a `Fatal` domain error if the operation fails.

**Example:**
```rs
// Load with default context settings
model.load_model("llama-2", None).await?;

// Load with a specific context length of 4096
model.load_model("llama-2", Some(4096)).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [load_model](load_model.md)
- [load_model_with_context](load_model_with_context.md)
- [Message](Message.md)
- [ApiToolCall](ApiToolCall.md)
- [ApiFunction](ApiFunction.md)
<!-- OMEN:SEE_ALSO:END -->
