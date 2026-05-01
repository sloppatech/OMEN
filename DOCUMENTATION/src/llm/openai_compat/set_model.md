## set_model

**Syntax:**
```rs
pub fn set_model(&self, model: String);
```

**Description:**
Sets the currently loaded LLM model name within the LMStudio configuration. This method acquires an internal lock before updating the `model` field in the config struct.

**Parameters:**
- `model` — The string identifier or path of the new model to load.

**Example:**
```rs
// Set the active model for the client
lm_client.set_model("llama2-7b".to_string());
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Message](Message.md)
- [ApiToolCall](ApiToolCall.md)
- [ApiFunction](ApiFunction.md)
<!-- OMEN:SEE_ALSO:END -->
