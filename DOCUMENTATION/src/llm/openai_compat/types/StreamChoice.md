## StreamChoice

**Syntax:**
```rs
pub struct StreamChoice {
    #[serde(default)]
    pub delta: Option<StreamDelta>,
    pub finish_reason: Option<String>,
}
```

**Description:**
Represents a single choice within an LLM streaming response, containing the incremental content delta and optional termination status.

**Example:**
```rs
let choice = StreamChoice {
    delta: Some(StreamDelta::default()),
    finish_reason: None,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [StreamDelta](StreamDelta.md)
- [StreamToolCall](StreamToolCall.md)
- [StreamFunction](StreamFunction.md)
- [StreamChunk](StreamChunk.md)
- [ChatRequest](ChatRequest.md)
- [EmbeddingsRequest](EmbeddingsRequest.md)
- [EmbeddingsResponse](EmbeddingsResponse.md)
- [EmbeddingData](EmbeddingData.md)
<!-- OMEN:SEE_ALSO:END -->
