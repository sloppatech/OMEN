## ChatRequest

**Syntax:**
```rs
pub(super) struct ChatRequest {
    pub(super) model: String,
    pub(super) messages: Vec<super::Message>,
    pub(super) stream: bool,
    pub(super) temperature: f32,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(super) tools: Vec<serde_json::Value>,
}
```

**Description:**
Represents the payload required to initiate a chat completion request with LM Studio. It defines the target model, conversation history, generation parameters, and optional tool definitions.

**Parameters:**
- `model` — The identifier of the language model to use for inference.
- `messages` — A vector containing the sequence of messages (user/assistant/system) forming the current conversation context.
- `stream` — If true, enables streaming mode where responses are returned incrementally; if false, returns the full response at once.
- `temperature` — Controls the randomness and creativity of the generated text (higher values result in more diverse outputs).
- `tools` — An optional vector of tool definitions provided as JSON values; skipped during serialization if empty to reduce payload size.

**Returns:**
None (this is a data structure, not a function).

**Example:**
```rs
// Constructing a ChatRequest for LM Studio
let request = ChatRequest {
    model: "llama-2".to_string(),
    messages: vec![Message::user("Hello!")],
    stream: true,
    temperature: 0.7,
    tools: vec![], // Empty vector is skipped by serde
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [StreamToolCall](StreamToolCall.md)
- [StreamFunction](StreamFunction.md)
- [StreamDelta](StreamDelta.md)
- [StreamChoice](StreamChoice.md)
- [StreamChunk](StreamChunk.md)
- [EmbeddingsRequest](EmbeddingsRequest.md)
- [EmbeddingsResponse](EmbeddingsResponse.md)
- [EmbeddingData](EmbeddingData.md)
<!-- OMEN:SEE_ALSO:END -->
