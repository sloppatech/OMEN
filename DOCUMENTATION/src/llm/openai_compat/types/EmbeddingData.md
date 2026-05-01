## EmbeddingData

**Syntax:**
```rs
pub(super) struct EmbeddingData {
    pub(super) embedding: Vec<f32>,
}
```

**Description:**
Holds the raw floating-point vector data resulting from an LLM embedding operation. This structure encapsulates the numerical representation of text or objects for similarity analysis.

**Example:**
```rs
// Accessing the raw vector after receiving EmbeddingData
let dimensions: &[f32] = &data.embedding; 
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
