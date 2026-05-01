## MockLlmStop

**Syntax:**
```rs
struct MockLlmStop;
```

**Description:**
A marker struct used within agent orchestrator tests to signal an LLM stop condition without tool calls. It acts as a unit type to indicate termination flow.

**Example:**
```rs
// Initialize the stop marker in a test scenario
let event = MockLlmStop;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
- [load_model](load_model.md)
- [unload_model](unload_model.md)
- [NoopStorage](NoopStorage.md)
<!-- OMEN:SEE_ALSO:END -->
