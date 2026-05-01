## embeddings

**Syntax:**
```rs
async fn embeddings(&self, _model: &str, _input: &str) -> Result<Vec<f32>, DomainError>
```

**Description:**
Calculates the numerical vector representation (embedding) of a given text input using a specified model. This is crucial for semantic similarity searches and advanced NLP tasks.

**Parameters:**
- `_model` — The identifier string specifying which embedding model to use (e.g., "text-embedding-ada-002").
- `_input` — The string content that needs to be converted into a vector embedding.

**Returns:**
A `Result` containing a vector of floating-point numbers (`Vec<f32>`) representing the calculated embeddings, or a `DomainError` if processing fails.

**Example:**
```rs
// Assuming 'self' is an instance of the orchestrator
let model = "text-embedding-ada-002";
let text_input = "The quick brown fox jumps over the lazy dog.";

match self.embeddings(model, text_input).await {
    Ok(embeddings) => println!("Successfully generated embeddings with {} dimensions.", embeddings.len()),
    Err(e) => eprintln!("Failed to generate embeddings: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [ResponsePlan](ResponsePlan.md)
- [CallSnapshot](CallSnapshot.md)
- [CapturingLlm](CapturingLlm.md)
- [snapshots](snapshots.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
<!-- OMEN:SEE_ALSO:END -->
