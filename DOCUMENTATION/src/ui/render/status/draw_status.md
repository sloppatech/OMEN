## draw_status

**Syntax:**
```rs
pub fn draw_status(frame: &mut Frame, area: Rect, state: &StatusBarState, theme: &crate::ui::theme::Theme);
```

**Description:**  
Renders the application's status bar into a given UI frame area, reflecting connectivity, model state, context usage, and generation progress.

**Parameters:**
- `frame` — The terminal/UI frame where the status bar is rendered.
- `area` — The rectangular region allocated for displaying the status bar.
- `state` — Current application state containing connectivity, model info, tokens used, phases, and more.
- `theme` — Theme object providing colors and styles for consistent UI appearance.

**Returns:**  
This function does not return a value; it directly updates the provided `frame`.

**Example:**
```rs
draw_status(&mut frame, area, &status_state, &app_theme);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [format_elapsed](format_elapsed.md)
- [StatusBarState](StatusBarState.md)
- [draw_status_bar](draw_status_bar.md)
<!-- OMEN:SEE_ALSO:END -->
