## handle_help_overlay

**Syntax:**
```rs
pub(super) fn handle_help_overlay(app: &mut App, key: KeyEvent) -> bool
```

**Description:**
Processes keyboard input for the help overlay pane when it is currently visible. It handles navigation actions such as scrolling and closing the overlay.

**Parameters:**
- `app` — A mutable reference to the application state.
- `key` — The key event to be evaluated.

**Returns:**
`true` if the help overlay was active and the input was processed; `false` if the overlay was not visible.

**Example:**
```rs
if handle_help_overlay(&mut app, event.key) {
    return true; // Input consumed by help overlay
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_plan_overlay_dismiss](handle_plan_overlay_dismiss.md)
<!-- OMEN:SEE_ALSO:END -->
