## save_all_config_changes

**Syntax:**
```rs
async fn save_all_config_changes(&mut self)
```

**Description:**
Applies pending configuration changes to the runtime environment and persists them to the disk. On success, it updates the editor's baseline state and broadcasts a system-wide configuration change event.

**Parameters:**
- `self` — A mutable reference to the action handler instance.

**Example:**
```rs
// Saving current UI configuration changes to disk
await action_handler.save_all_config_changes();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [apply_config_to_runtime](apply_config_to_runtime.md)
- [discard_config_changes](discard_config_changes.md)
<!-- OMEN:SEE_ALSO:END -->
