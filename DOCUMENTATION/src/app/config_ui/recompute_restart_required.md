## recompute_restart_required

**Syntax:**
```rs
pub(crate) fn recompute_restart_required(&mut self);
```

**Description:**
Evaluates whether a system restart is required by comparing current storage against the baseline configuration. Updates the `restart_required` flag on the editor instance accordingly.

**Parameters:**
- `self` — Mutable reference to the config editor instance being updated.

**Example:**
```rs
// Triggered when configuration changes are detected
config_ui.recompute_restart_required();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [open_config_view](open_config_view.md)
- [close_config_view](close_config_view.md)
- [toggle_bool_field](toggle_bool_field.md)
<!-- OMEN:SEE_ALSO:END -->
