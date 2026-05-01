## EmptyMode

**Syntax:**
```rs
EmptyMode::DoneEmpty
EmptyMode::StopEmpty
```

**Description:**
Represents possible terminal states or signaling conditions within the agent orchestration process.

**Parameters:**
None

**Returns:**
N/A

**Example:**
```rs
// Check if the assistant output indicates completion
if status == EmptyMode::DoneEmpty then
    ShowSuccessMessage()
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockLlmEmptyAssistant](MockLlmEmptyAssistant.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
- [load_model](load_model.md)
- [unload_model](unload_model.md)
<!-- OMEN:SEE_ALSO:END -->
