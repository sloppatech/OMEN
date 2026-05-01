## is_indexed

**Syntax:**
```rs
pub fn is_indexed(&self) -> bool
```

**Description:**
Checks the atomic flag to determine if the current bus command has been indexed. Returns `true` if indexed, otherwise `false`.

**Parameters:**
- None

**Returns:**
The boolean value of the internal `indexed` atomic variable.

**Example:**
```rs
if command.is_indexed() {
    // Proceed with logic for indexed commands
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockHealthLogs](MockHealthLogs.md)
- [tail_audit_log](tail_audit_log.md)
- [MockLlm](MockLlm.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
<!-- OMEN:SEE_ALSO:END -->
