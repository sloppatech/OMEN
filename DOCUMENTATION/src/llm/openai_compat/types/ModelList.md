## ModelList

**Syntax:**
```rs
pub(super) struct ModelList {
    #[serde(default)]
    pub(super) data: Vec<Model>,
    #[serde(default)]
    pub(super) models: Vec<Model>,
}
```

**Description:**
Defines a container structure for storing model lists retrieved from an LM Studio instance, accommodating both structured and standard model collections via Serde deserialization.

**Example:**
```rs
// Initialize empty ModelList for JSON deserialization
let list = ModelList {
    data: Vec::new(),
    models: Vec::new(),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Model](Model.md)
- [StreamToolCall](StreamToolCall.md)
- [StreamFunction](StreamFunction.md)
- [StreamDelta](StreamDelta.md)
- [StreamChoice](StreamChoice.md)
- [StreamChunk](StreamChunk.md)
- [ChatRequest](ChatRequest.md)
- [EmbeddingsRequest](EmbeddingsRequest.md)
<!-- OMEN:SEE_ALSO:END -->
