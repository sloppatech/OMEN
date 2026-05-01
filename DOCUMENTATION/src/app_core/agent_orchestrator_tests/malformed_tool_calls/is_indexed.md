## is_indexed

**Syntax:**
```rs
fn is_indexed(&self) -> bool
```

**Description:**
Returns a boolean indicating whether the current object instance is indexed. This method currently always returns `true`.

**Parameters:**
- `&self` — A reference to the calling structure, allowing access to its state.

**Returns:**
A boolean (`bool`) value which is always `true`, signifying that the object is considered indexed.

**Example:**
```rs
let instance = // ... initialize object;
if instance.is_indexed() {
    // Object is indexed and can proceed with related operations.
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockLlmMalformedToolCalls](MockLlmMalformedToolCalls.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
- [load_model](load_model.md)
- [unload_model](unload_model.md)
<!-- OMEN:SEE_ALSO:END -->
