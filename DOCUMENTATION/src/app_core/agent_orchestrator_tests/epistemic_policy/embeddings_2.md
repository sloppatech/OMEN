## embeddings

**Syntax:**
```rs
async fn embeddings(&self, model: &str, input: &str) -> Result<Vec<f32>, DomainError>
```

**Description:**
Generates a numerical vector representation (embedding) for the given input string using the specified language model. This function is typically used to capture semantic meaning for comparison or retrieval tasks.

**Parameters:**
- `model` — The identifier string specifying which embedding model should be used (e.g., "text-embedding-ada-002").
- `input` — The text content that needs to be converted into an embedding vector.

**Returns:**
A `Result` containing a vector of floating-point numbers (`Vec<f32>`) representing the embedding, or a `DomainError` if model loading or generation fails.

**Example:**
```rs
let embeddings = self.embeddings("text-embedding-ada", "Hello World").await;
match embeddings {
    Ok(vector) => println!("Successfully generated embedding of size: {}", vector.len()),
    Err(e) => eprintln!("Failed to generate embeddings: {:?}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [embeddings](embeddings.md)
- [new](new_2.md)
- [LlmSnapshot](LlmSnapshot.md)
- [CapturingEpistemicLlm](CapturingEpistemicLlm.md)
- [snapshots](snapshots.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
<!-- OMEN:SEE_ALSO:END -->
