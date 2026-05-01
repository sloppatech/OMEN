## draw_input

**Syntax:**
```rs
pub fn draw_input(
    frame: &mut Frame,
    area: Rect,
    input_buffer: &str,
    focus: &str,
    generating: bool,
    theme: &crate::ui::theme::Theme,
)
```

**Description:**
Renders the text input pane within a specified area, handling automatic scrolling and cursor positioning based on content length and focus state. It draws a bordered block with dynamic styling depending on whether the Input pane is active.

**Parameters:**
- `frame` — The rendering frame used to draw widgets.
- `area` — The rectangular region where the input pane should be drawn.
- `input_buffer` — The current text content of the input pane.
- `focus` — A string indicating which element currently has focus (e.g., "Input").
- `generating` — Boolean flag; if true, cursor positioning is suppressed to prevent flickering during generation.
- `theme` — The theme object used to determine colors for active/inactive borders and text.

**Returns:**
None (void function).

**Example:**
```rs
// Inside a render loop:
draw_input(
    frame,
    input_rect,
    &user_text,
    "Input", // Set focus to this pane
    false,   // Not generating
    &theme
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [draw_terminal](draw_terminal.md)
- [draw_host_input](draw_host_input.md)
- [draw_tool_pane](draw_tool_pane.md)
- [ArtifactDrawState](ArtifactDrawState.md)
- [draw_artifact](draw_artifact.md)
<!-- OMEN:SEE_ALSO:END -->
