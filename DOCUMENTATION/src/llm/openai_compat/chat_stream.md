## chat_stream

**Syntax:**
```rs
pub async fn chat_stream(&self, messages: Vec<Message>, tools: Vec<serde_json::Value>) -> Result<reqwest::Response>
```

**Description:**
Initiates an asynchronous streaming chat request to the LM Studio API endpoint and returns the raw HTTP response. It handles configuration retrieval (model, temperature) and validates that the server response indicates success before returning.

**Parameters:**
- `messages` — A vector of `Message` objects representing the conversation history for the current session.
- `tools` — A vector of JSON values defining available tools that the model can use during generation.

**Returns:**
A `Result<reqwest::Response>` containing the HTTP response on success, or an error describing the failure (including status code and body) if the request fails.

**Example:**
```rs
let messages = vec![Message { role: Role::User, content: "Hello".to_string() }];
let tools = vec![];
match client.chat_stream(messages, tools).await {
    Ok(response) => println!("Stream started with status {}", response.status()),
    Err(e) => eprintln!("Chat failed: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Message](Message.md)
- [base_url](base_url.md)
- [get_model](get_model.md)
- [ApiToolCall](ApiToolCall.md)
- [ApiFunction](ApiFunction.md)
<!-- OMEN:SEE_ALSO:END -->
