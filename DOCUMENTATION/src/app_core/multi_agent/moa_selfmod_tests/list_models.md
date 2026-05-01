## list_models

**Syntax:**
```rs
async fn list_models(&self) -> Result<Vec<String>, DomainError>;
```

**Description:**
An asynchronous method that retrieves a list of available models. Currently, it returns an empty list as a placeholder implementation.

**Returns:**
A `Result` containing either a vector of model identifiers (strings) or a `DomainError` if retrieval fails.

**Example:**
```rs
// Minimal usage example
let result = self.list_models().await;
match result {
    Ok(models) => println!("Models: {:?}", models), // Will print "Models: []" in this implementation
    Err(e) => eprintln!("Error listing models: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [MockLlm](MockLlm.md)
- [sampling_temperature](sampling_temperature.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_with_sampling](chat_complete_with_sampling.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
<!-- OMEN:SEE_ALSO:END -->
