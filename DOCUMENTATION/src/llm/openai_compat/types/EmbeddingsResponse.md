## EmbeddingsResponse

**Syntax:**
```rs
pub(super) struct EmbeddingsResponse {
    pub(super) data: Vec<EmbeddingData>,
}
```

**Description:**
Represents the response payload from an LLM embeddings request, containing a list of generated vector embeddings.

**Parameters:**
- `data` — A vector (`Vec`) containing the individual `EmbeddingData` objects returned by the model for each input.

**Returns:**
N/A (This is a struct definition).

**Example:**
```rs
// Example usage pattern:
let response: EmbeddingsResponse = serde_json::from_str(json_string)?;
for item in &response.data {
    // Process each embedding vector
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EmbeddingData](EmbeddingData.md)
- [StreamToolCall](StreamToolCall.md)
- [StreamFunction](StreamFunction.md)
- [StreamDelta](StreamDelta.md)
- [StreamChoice](StreamChoice.md)
- [StreamChunk](StreamChunk.md)
- [ChatRequest](ChatRequest.md)
- [EmbeddingsRequest](EmbeddingsRequest.md)
<!-- OMEN:SEE_ALSO:END -->
