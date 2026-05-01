## StreamFunction

**Syntax:**
```rs
pub struct StreamFunction {
    pub name: Option<String>,
    pub arguments: Option<String>,
}
```

**Description:**
Represents a function definition within the stream context, containing its identifier and invocation parameters. This structure is used to pass function metadata during streaming operations in LLM interactions.

**Parameters:**
- `name` — The optional name of the function being streamed.
- `arguments` — The optional string representation of arguments passed to the function.

**Example:**
```rs
// Minimal usage example
let func = StreamFunction {
    name: Some("get_weather".to_string()),
    arguments: None,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [StreamToolCall](StreamToolCall.md)
- [StreamDelta](StreamDelta.md)
- [StreamChoice](StreamChoice.md)
- [StreamChunk](StreamChunk.md)
- [ChatRequest](ChatRequest.md)
- [EmbeddingsRequest](EmbeddingsRequest.md)
- [EmbeddingsResponse](EmbeddingsResponse.md)
- [EmbeddingData](EmbeddingData.md)
<!-- OMEN:SEE_ALSO:END -->
