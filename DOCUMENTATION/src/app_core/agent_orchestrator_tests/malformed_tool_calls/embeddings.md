## embeddings

**Syntax:**
```rs
async fn embeddings(&self, model: &str, input: &str) -> Result<Vec<f32>, DomainError>
```

**Description:**
Generates a numerical vector representation (embedding) for the given text input using a specified language model. This function handles asynchronous API calls to external embedding services.

**Parameters:**
- `model` — The identifier or name of the embedding model to use (e.g., "text-embedding-ada-002").
- `input` — The string content that needs to be converted into an embedding vector.

**Returns:**
A `Result` containing a vector (`Vec<f32>`) representing the embedding if successful, or a `DomainError` describing the failure reason.

**Example:**
```rs
let result = self.embeddings("text-embedding", "Hello world").await;
match result {
    Ok(vector) => println!("Embedding vector generated: {:?}", vector),
    Err(e) => eprintln!("Failed to generate embeddings: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockLlmMalformedToolCalls](MockLlmMalformedToolCalls.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [load_model](load_model.md)
- [unload_model](unload_model.md)
- [MockStorage](MockStorage.md)
<!-- OMEN:SEE_ALSO:END -->
