## embeddings

**Syntax:**
```rs
async fn embeddings(&self, model: &str, input: &str) -> Result<Vec<f32>, DomainError>
```

**Description:**
Generates a vector of floating-point numbers representing the semantic embedding for the given input text using the specified model. This function is an asynchronous operation.

**Parameters:**
- `model` — The identifier string specifying which embedding model to use (e.g., "text-embedding-ada-002").
- `input` — The string content that needs to be converted into a numerical vector representation.

**Returns:**
A `Result` containing a `Vec<f32>` upon success, or a `DomainError` if the embedding process fails.

**Example:**
```rs
let model_name = "some-model";
let text = "Hello world of embeddings.";

match self.embeddings(model_name, text).await {
    Ok(embedding) => println!("Successfully generated embedding vector with {} dimensions.", embedding.len()),
    Err(e) => eprintln!("Failed to generate embeddings: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [LlmSnapshot](LlmSnapshot.md)
- [CapturingEpistemicLlm](CapturingEpistemicLlm.md)
- [snapshots](snapshots.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
<!-- OMEN:SEE_ALSO:END -->
