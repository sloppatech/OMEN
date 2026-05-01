## chat_complete

**Syntax:**
```rs
pub async fn chat_complete(&self, messages: Vec<Message>, tools: Vec<serde_json::Value>) -> Result<serde_json::Value>
```

**Description:**
Initiates an asynchronous AI chat completion request using the provided message history and optional function call tools. This method acts as a public wrapper that internally invokes `chat_complete_with_gate` with gating enabled.

**Parameters:**
- `messages` — A vector of `Message` objects representing the conversation history to be processed by the LLM.
- `tools` — A vector of JSON values defining available functions or tools that the model can call during generation.

**Returns:**
A `Result` containing a `serde_json::Value` which holds the raw response from the LM Studio API upon successful completion, or an error describing the failure.

**Example:**
```rs
// Minimal usage example assuming Message and Result types are defined elsewhere
let result = lm_instance.chat_complete(messages, tools).await?;
println!("Response: {}", result);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Message](Message.md)
- [chat_complete_with_gate](chat_complete_with_gate.md)
- [chat_complete](chat_complete_2.md)
- [ApiToolCall](ApiToolCall.md)
- [ApiFunction](ApiFunction.md)
<!-- OMEN:SEE_ALSO:END -->
