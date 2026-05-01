## draw_status_bar

**Syntax:**
```rs
pub fn draw_status_bar(frame: &mut Frame, area: Rect, theme: &crate::ui::theme::Theme)
```

**Description:**
Renders a status bar widget with only the top border visible. The border style is dynamically set based on the provided application theme.

**Parameters:**
- `frame` — A mutable reference to the terminal frame used for rendering operations.
- `area` — The rectangular area coordinates where the status bar should be drawn.
- `theme` — A reference to the current UI theme, providing styling such as border colors and styles.

**Returns:**
None (void function).

**Example:**
```rs
// Minimal usage example in a Tui widget context
fn draw_status_bar(frame: &mut Frame, area: Rect, theme: &Theme) {
    let block = Block::default()
        .borders(Borders::TOP)
        .border_style(theme.border_active());
    frame.render_widget(block, area);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [format_elapsed](format_elapsed.md)
- [StatusBarState](StatusBarState.md)
- [draw_status](draw_status.md)
<!-- OMEN:SEE_ALSO:END -->
