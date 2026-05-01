## MockLlmEmptyAssistant

**Syntax:**
```rs
struct MockLlmEmptyAssistant {
    mode: EmptyMode,
}
```

**Description:**
A mock structure used during testing to represent an LLM assistant that provides no actual logic or functionality. It is typically initialized with a specific `EmptyMode`.

**Example:**
```rs
let empty_assistant = MockLlmEmptyAssistant { mode: EmptyMode::Test };
// Use empty_assistant in the agent orchestrator tests.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EmptyMode](EmptyMode.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
- [load_model](load_model.md)
- [unload_model](unload_model.md)
<!-- OMEN:SEE_ALSO:END -->
