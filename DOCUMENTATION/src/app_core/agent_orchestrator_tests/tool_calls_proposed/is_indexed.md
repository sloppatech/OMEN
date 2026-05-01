## is_indexed

**Syntax:**
```rs
fn is_indexed(&self) -> bool
```

**Description:**
Indicates whether the current proposed tool call instance is considered indexed within the agent orchestrator state.

**Returns:**
Always returns `true`.

**Example:**
```rs
if tool_call.is_indexed() {
    // Handle as an indexed item
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockLlm](MockLlm.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
- [load_model](load_model.md)
- [unload_model](unload_model.md)
<!-- OMEN:SEE_ALSO:END -->
