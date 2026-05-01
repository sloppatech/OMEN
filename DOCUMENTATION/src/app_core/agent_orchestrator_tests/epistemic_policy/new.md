## new

**Syntax:**
```rs
fn new(response: &str) -> Self
```

**Description:**
Initializes a new instance of the orchestrator, setting up its internal state and storing the provided response string.

**Parameters:**
- `response` — The initial textual response content used to configure the object upon creation.

**Returns:**
A fully initialized instance of the structure (`Self`).

**Example:**
```rs
let agent = AgentOrchestrator::new("Initial policy decision made.");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [snapshots](snapshots.md)
- [LlmSnapshot](LlmSnapshot.md)
- [CapturingEpistemicLlm](CapturingEpistemicLlm.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
<!-- OMEN:SEE_ALSO:END -->
