## apply_config_to_runtime

**Syntax:**
```rs
pub(super) async fn apply_config_to_runtime(&mut self)
```

**Description:**
Synchronizes the active runtime state with the current configuration settings. This includes updating UI pane visibility, applying LLM session parameters via the command bus, loading themes, and synchronizing the vector database.

**Example:**
```rs
// Applying new configurations to the running session
await config_action.apply_config_to_runtime();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [save_all_config_changes](save_all_config_changes.md)
- [discard_config_changes](discard_config_changes.md)
<!-- OMEN:SEE_ALSO:END -->
