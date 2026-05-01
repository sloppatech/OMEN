## chat_complete

**Syntax:**
```rs
async fn chat_complete(
    &self,
    messages: Vec<Message>,
    tools: Vec<serde_json::Value>,
) -> Result<serde_json::Value, DomainError>
```

**Description:**
Asynchronously simulates generating a chat completion response based on provided messages and available tools. This method returns a structured JSON object representing the model's output choices.

**Parameters:**
- `messages` — A vector of `Message` objects containing the conversation history and context for the completion request.
- `tools` — A vector of tool definitions that the language model can use to generate function calls or improve its response.

**Returns:**
A `Result` which, upon success (`Ok`), contains a `serde_json::Value` structured as the LLM API's choices object (e.g., `{"choices": [...]}`).

**Example:**
```rs
let messages = vec![/* ... */];
let tools = vec![/* ... */];

// Assume 'self' is an initialized agent orchestrator instance
match self.chat_complete(messages, tools).await {
    Ok(response) => println!("Completion successful: {}", response),
    Err(e) => eprintln!("Failed to complete chat: {:?}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockLlmMalformedToolCalls](MockLlmMalformedToolCalls.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
- [load_model](load_model.md)
- [unload_model](unload_model.md)
- [MockStorage](MockStorage.md)
<!-- OMEN:SEE_ALSO:END -->
