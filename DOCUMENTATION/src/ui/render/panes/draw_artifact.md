## draw_artifact

**Syntax:**
```rs
pub fn draw_artifact(
    frame: &mut Frame,
    area: Rect,
    state: &mut ArtifactDrawState,
    theme: &crate::ui::theme::Theme,
);
```

**Description:**
Renders the artifact pane within a TUI block, displaying either an active code editor with syntax highlighting, a documentation progress indicator, or a placeholder state. It handles cursor management and dynamically updates based on the current `ArtifactDrawState` and theme settings.

**Parameters:**
- `frame` — The render context used to draw widgets and manage cursors.
- `area` — The rectangular screen area allocated for this pane.
- `state` — Mutable reference containing the artifact buffer, cursor positions, focus status, and document progress/summary data.
- `theme` — Provides color styles (foreground, background) and border appearance based on focus state.

**Example:**
```rs
// Minimal usage example within a main render loop
draw_artifact(
    frame, 
    area_rect, 
    &mut artifact_state, 
    ui_theme
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ArtifactDrawState](ArtifactDrawState.md)
- [draw_terminal](draw_terminal.md)
- [draw_host_input](draw_host_input.md)
- [draw_tool_pane](draw_tool_pane.md)
- [draw_input](draw_input.md)
<!-- OMEN:SEE_ALSO:END -->
