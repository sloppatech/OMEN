## StreamToolCall

**Syntax:**
```rs
pub struct StreamToolCall {
    pub id: Option<String>,
    #[serde(default)]
    pub index: usize,
    #[allow(dead_code)]
    #[serde(rename = "type")]
    pub r#type: Option<String>,
    #[serde(default)]
    pub function: StreamFunction,
}
```

**Description:**
Represents a single tool call event within an LLM stream response, containing the call's identifier, sequence index, type classification, and associated function arguments.

**Parameters:**
- `id` — The unique identifier for this specific tool call (optional).
- `index` — The zero-based position of this tool call in the array of calls.
- `type` — The type classification string (e.g., "function"), typically renamed from JSON field "type".
- `function` — A structured object containing the function name and its arguments.

**Returns:**
None (This is a data structure definition).

**Example:**
```rs
let call = StreamToolCall {
    id: Some("call_123".to_string()),
    index: 0,
    r#type: Some("function".to_string()),
    function: StreamFunction::new("get_weather", json!({"location": "Seattle"})),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [StreamFunction](StreamFunction.md)
- [StreamDelta](StreamDelta.md)
- [StreamChoice](StreamChoice.md)
- [StreamChunk](StreamChunk.md)
- [ChatRequest](ChatRequest.md)
- [EmbeddingsRequest](EmbeddingsRequest.md)
- [EmbeddingsResponse](EmbeddingsResponse.md)
- [EmbeddingData](EmbeddingData.md)
<!-- OMEN:SEE_ALSO:END -->
