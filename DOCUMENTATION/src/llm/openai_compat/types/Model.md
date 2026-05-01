## Model

**Syntax:**
```rs
pub struct Model {
    #[serde(alias = "key")]
    pub id: String,
    #[allow(dead_code)]
    pub state: Option<String>,
    #[serde(default)]
    pub loaded_instances: Vec<LoadedInstance>,
}
```

**Description:**
Represents an LLM model within the LM Studio environment, containing its unique identifier, current runtime state, and a list of active instances.

**Example:**
```rs
let model = Model {
    id: "llama-2".to_string(),
    state: Some("Loaded".into()),
    loaded_instances: vec![],
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LoadedInstance](LoadedInstance.md)
- [StreamToolCall](StreamToolCall.md)
- [StreamFunction](StreamFunction.md)
- [StreamDelta](StreamDelta.md)
- [StreamChoice](StreamChoice.md)
- [StreamChunk](StreamChunk.md)
- [ChatRequest](ChatRequest.md)
- [EmbeddingsRequest](EmbeddingsRequest.md)
<!-- OMEN:SEE_ALSO:END -->
