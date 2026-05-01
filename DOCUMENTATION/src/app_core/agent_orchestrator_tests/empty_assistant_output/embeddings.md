## embeddings

**Syntax:**
```rs
embeddings(const Model: string; const Input: string): Result<TArray<Float>; TDomainError>
```

**Description:**
Generates an embedding vector for the given input text using a specified language model. This method is typically used to convert textual data into numerical representations suitable for semantic searching or similarity calculations.

**Parameters:**
- `Model` — The identifier string specifying which embedding model should be used (e.g., "text-embedding-ada-002").
- `Input` — The input text string that needs to be converted into an embedding vector.

**Returns:**
A `Result<Vec<f32>, DomainError>` containing a vector of floating-point numbers if successful, or a domain error otherwise.

**Example:**
```rs
// Get embeddings for the phrase "Hello world" using model 'text-ada'
let result = orchestrator.embeddings("text-ada", "Hello world"); 
if let Ok(vector) = result {
    println!("Embedding generated successfully.");
} else {
    // Handle DomainError
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EmptyMode](EmptyMode.md)
- [MockLlmEmptyAssistant](MockLlmEmptyAssistant.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [load_model](load_model.md)
- [unload_model](unload_model.md)
<!-- OMEN:SEE_ALSO:END -->
