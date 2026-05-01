## load_model

**Syntax:**
```rs
async fn load_model(&self, model_id: &str, context_length: Option<usize>) -> Result<(), DomainError>
```

**Description:**
Asynchronously loads a specified language model, initializing the orchestrator with the required configuration.

**Parameters:**
- `model_id` — The unique identifier of the model to be loaded (e.g., "gpt-4").
- `context_length` — An optional maximum context length in tokens for the loaded model's window.

**Returns:**
A `Result` indicating success (`Ok(())`) if the model was successfully loaded and initialized, or a `DomainError` otherwise.

**Example:**
```rs
let model_id = "openai-gpt35";
let result = self.load_model(model_id, Some(4096)).await;
match result {
    Ok(()) => println!("Model loaded successfully."),
    Err(e) => eprintln!("Failed to load model: {}", e),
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
- [embeddings](embeddings.md)
- [unload_model](unload_model.md)
<!-- OMEN:SEE_ALSO:END -->
