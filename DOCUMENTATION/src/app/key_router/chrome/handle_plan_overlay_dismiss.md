## handle_plan_overlay_dismiss

**Syntax:**
```rs
pub(super) fn handle_plan_overlay_dismiss(app: &mut App, key: KeyEvent) -> bool
```

**Description:**
Checks for specific dismissal input events to hide the plan overlay pane.

**Parameters:**
- `app` — A mutable reference to the application state.
- `key` — The keyboard event to evaluate for dismissal triggers.

**Returns:**
`true` if the key event matched a dismissal command (Esc or Ctrl+P) and the pane was closed; otherwise, `false`.

**Example:**
```rs
if handle_plan_overlay_dismiss(&mut app, key) {
    // The plan overlay was successfully dismissed
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_help_overlay](handle_help_overlay.md)
<!-- OMEN:SEE_ALSO:END -->
