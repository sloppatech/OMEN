## is_indexed

**Syntax:**
```rs
fn is_indexed(&self) -> bool;
```

**Description:**
Checks whether the current instance or state is considered indexed. In this specific implementation, the method always returns `true`.

**Returns:**
`bool` — Always returns `true`, indicating an indexed status regardless of internal state.

**Example:**
```rs
// Checking if the object reports as indexed
if agent.is_indexed() {
    // Proceed with logic assuming it is indexed
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockLlmStop](MockLlmStop.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
- [load_model](load_model.md)
- [unload_model](unload_model.md)
<!-- OMEN:SEE_ALSO:END -->
