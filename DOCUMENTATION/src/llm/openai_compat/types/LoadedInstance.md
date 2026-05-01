## LoadedInstance

**Syntax:**
```rs
pub struct LoadedInstance {
    pub id: String,
}
```

**Description:**
Represents a loaded model instance within the LMStudio context, uniquely identified by its internal string ID.

**Example:**
```rs
let instance = LoadedInstance {
    id: "model-42".to_string(),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [StreamToolCall](StreamToolCall.md)
- [StreamFunction](StreamFunction.md)
- [StreamDelta](StreamDelta.md)
- [StreamChoice](StreamChoice.md)
- [StreamChunk](StreamChunk.md)
- [ChatRequest](ChatRequest.md)
- [EmbeddingsRequest](EmbeddingsRequest.md)
- [EmbeddingsResponse](EmbeddingsResponse.md)
<!-- OMEN:SEE_ALSO:END -->
