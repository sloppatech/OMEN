## draw_health_overlay

**Syntax:**
```rs
pub fn draw_health_overlay(
    frame: &mut Frame, 
    area: Rect, 
    ui_state: &UIState, 
    theme: &crate::ui::theme::Theme
)
```

**Description:**
Draws a health and metrics overlay panel displaying system status information including connection state, model usage, context consumption, tool call logs, and audit entries. The overlay contains three tabs (Summary, Events, Tools) with scrollable content and keyboard navigation support.

**Parameters:**
- `frame` — TUI rendering frame used to draw the widget onto the terminal buffer
- `area` — Rect defining the available screen space where the overlay will be positioned and sized
- `ui_state` — UIState containing all health metrics, connection status, tool call logs, audit entries, and current tab selection
- `theme` — Theme providing styling configuration for colors, borders, fonts, and active/inactive states

**Returns:**
N/A (void function that renders directly to the frame buffer)

**Example:**
```rs
// Called during main render loop when health overlay is visible
draw_health_overlay(
    &mut frame, 
    screen_rect, 
    &ui_state, 
    &theme
);
```
