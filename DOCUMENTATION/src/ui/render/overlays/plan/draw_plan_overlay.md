## draw_plan_overlay

**Syntax:**
```rs
pub fn draw_plan_overlay(frame: &mut Frame, area: Rect, plan_content: &str, theme: &crate::ui::theme::Theme)
```

**Description:**
Renders a centered plan content overlay within the specified screen area using the provided UI theme. The dialog includes a bordered title and automatically calculates dimensions to fit the available space while maintaining minimum size constraints.

**Parameters:**
- `frame` — Reference to the terminal frame used for rendering operations.
- `area` — The rectangular region in which the overlay must be centered and contained.
- `plan_content` — The string content to display inside the plan dialog body.
- `theme` — Theme configuration providing colors and styles for background, borders, and text.

**Example:**
```rs
// Renders a plan window within the given area using current theme
draw_plan_overlay(&mut frame, screen_area, "Plan details here...", &app.theme);
```
