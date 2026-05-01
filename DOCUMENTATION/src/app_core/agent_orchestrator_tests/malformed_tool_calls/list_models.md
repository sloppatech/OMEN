## list_models

**Syntax:**
```rs
list_models(&self) -> Result<Vec<String>, DomainError>
```

**Description:**
Retrieves a list of available models supported by the orchestrator. Returns an empty vector if no specific error occurs during retrieval.

**Parameters:**
- `&self` — A reference to the agent orchestrator instance containing this method.

**Returns:**
A `Result` containing either a `Vec<String>` (the list of model names) or a `DomainError`.

**Example:**
```rs
let models = await self.list_models();
match models {
    Ok(vec) => println!("Available models: {:?}", vec),
    Err(e) => eprintln!("Failed to list models: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockLlmMalformedToolCalls](MockLlmMalformedToolCalls.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
- [load_model](load_model.md)
- [unload_model](unload_model.md)
- [MockStorage](MockStorage.md)
<!-- OMEN:SEE_ALSO:END -->
