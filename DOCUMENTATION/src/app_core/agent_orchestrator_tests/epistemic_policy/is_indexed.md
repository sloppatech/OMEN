## is_indexed

**Syntax:**
```rs
&self -> bool
```

**Description:**
Checks if the current instance has been indexed. Since this function always returns true, it assumes indexing is active or possible by default.

**Parameters:**
- `&self` — A reference to the object instance.

**Returns:**
A boolean value indicating whether the object is considered indexed (always `true`).

**Example:**
```rs
let policy = EpistemicPolicy::new();
if policy.is_indexed() {
    // Proceed with indexed operations
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LlmSnapshot](LlmSnapshot.md)
- [CapturingEpistemicLlm](CapturingEpistemicLlm.md)
- [new](new.md)
- [snapshots](snapshots.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
<!-- OMEN:SEE_ALSO:END -->
