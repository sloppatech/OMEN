## embeddings

**Syntax:**
```rs
pub async fn embeddings(&self, model: &str, input: &str) -> Result<Vec<f32>>
```

**Description:**
Sends a text string to the configured LM Studio endpoint to generate vector embeddings for the specified model. The function handles HTTP communication and returns the embedding vector of the first item in the response.

**Parameters:**
- `model` — The identifier of the embedding model to use (e.g., "nomic-embed-text").
- `input` — The text string to be converted into an embedding vector.

**Returns:**
A `Vec<f32>` containing the floating-point values representing the generated embedding, or an error if the request fails or returns no data.

**Example:**
```rs
let client = LMClient::new("http://localhost:1234").await?;
let vector = client.embeddings("nomic-embed-text", "Hello world").await?;
// vector now contains the embedding [0.1, -0.5, ...]
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [base_url](base_url.md)
- [acquire_gate](acquire_gate.md)
- [embeddings](embeddings_2.md)
- [Message](Message.md)
- [ApiToolCall](ApiToolCall.md)
- [ApiFunction](ApiFunction.md)
<!-- OMEN:SEE_ALSO:END -->
