## EmbeddingsRequest

**Syntax:**
```rs
pub(super) struct EmbeddingsRequest {
    pub(super) model: String,
    pub(super) input: String,
}
```

**Description:**
Represents a request payload for generating text embeddings within the LM Studio integration. Used to specify the target model and content for embedding generation.

**Parameters:**
- `model` — The identifier string for the embedding model to load or invoke.
- `input` — The text data that requires vectorization into an embedding representation.

**Example:**
```rs
let request = EmbeddingsRequest {
    model: "nomic-embed-text".to_string(),
    input: "Hello world".to_string(),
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
- [EmbeddingsResponse](EmbeddingsResponse.md)
- [EmbeddingData](EmbeddingData.md)
<!-- OMEN:SEE_ALSO:END -->
