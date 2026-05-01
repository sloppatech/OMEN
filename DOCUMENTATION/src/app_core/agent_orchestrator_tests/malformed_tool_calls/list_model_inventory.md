## list_model_inventory

**Syntax:**
```rs
fn list_model_inventory(&self) -> Result<Vec<crate::app_core::interfaces::LlmModelInfo>, DomainError>
```

**Description:**
Retrieves a list of all available Large Language Models (LLMs) known to the system. This is typically used for introspection and listing supported models.

**Parameters:**
- `&self` — A reference to the current agent orchestrator instance, required for accessing internal state or configuration.

**Returns:**
A `Result` containing a vector (`Vec`) of `LlmModelInfo`, where each element describes an available LLM model and its metadata.

**Example:**
```rs
// Assuming 'orchestrator' is an instance implementing the necessary traits
let models = orchestrator.list_model_inventory().await;
match models {
    Ok(inventory) => println!("Found {} models.", inventory.len()),
    Err(e) => eprintln!("Failed to list models: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockLlmMalformedToolCalls](MockLlmMalformedToolCalls.md)
- [list_models](list_models.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
- [load_model](load_model.md)
- [unload_model](unload_model.md)
- [MockStorage](MockStorage.md)
<!-- OMEN:SEE_ALSO:END -->
