## embeddings

**Syntax:**
```rs
async fn embeddings(&self, model: &str, input: &str) -> Result<Vec<f32>, DomainError>
```

**Description:**
Generates a vector embedding for the provided text input using the specified LLM model. This wrapper handles error conversion by mapping internal errors to fatal domain errors.

**Parameters:**
- `model` — The identifier of the LLM model to use for generating embeddings.
- `input` — The text string to be converted into an embedding vector.

**Returns:**
A `Result` containing a vector of 32-bit floating-point numbers (`Vec<f32>`) representing the embedding if successful, or a `DomainError` if the operation fails.

**Example:**
```rs
let embeddings = lm_instance.embeddings("llama-2", "Hello world").await?;
// Use embeddings vector...
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [embeddings](embeddings.md)
- [Message](Message.md)
- [ApiToolCall](ApiToolCall.md)
- [ApiFunction](ApiFunction.md)
<!-- OMEN:SEE_ALSO:END -->
