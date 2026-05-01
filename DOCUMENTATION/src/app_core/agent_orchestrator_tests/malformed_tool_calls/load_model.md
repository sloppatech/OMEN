## load_model

**Syntax:**
```rs
load_model(self: &Self, model_id: &str, context_length: Option<usize>) -> Result<(), DomainError>
```

**Description:**
Asynchronously loads a specified AI model instance using the provided ID and optional context length.

**Parameters:**
- `model_id` — The unique identifier string for the model to be loaded.
- `context_length` — An optional value specifying the desired maximum context window size (in tokens).

**Returns:**
A `Result<(), DomainError>` indicating success or failure during the loading process.

**Example:**
```rs
// Assuming self is a valid instance of the orchestrator
let result = await self.load_model("gpt-4o", Some(8192));
match result {
    Ok(_) => println!("Model loaded successfully."),
    Err(e) => eprintln!("Failed to load model: {:?}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockLlmMalformedToolCalls](MockLlmMalformedToolCalls.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
- [unload_model](unload_model.md)
- [MockStorage](MockStorage.md)
<!-- OMEN:SEE_ALSO:END -->
