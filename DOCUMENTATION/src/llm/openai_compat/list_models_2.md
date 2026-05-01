## list_models

**Syntax:**
```rs
async fn list_models(&self) -> Result<Vec<String>, DomainError>
```

**Description:**
Asynchronously retrieves a list of available language models from the LM Studio server. Converts any retrieval errors into fatal `DomainError` instances, ensuring the caller handles failures consistently.

**Parameters:**
- None

**Returns:**
A `Vec<String>` containing the names or identifiers of all available models on error-free execution.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [list_models](list_models.md)
- [Message](Message.md)
- [ApiToolCall](ApiToolCall.md)
- [ApiFunction](ApiFunction.md)
<!-- OMEN:SEE_ALSO:END -->
