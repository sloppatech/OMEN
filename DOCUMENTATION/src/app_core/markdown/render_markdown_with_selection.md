## render_markdown_with_selection

**Syntax:**
```rs
pub fn render_markdown_with_selection(
    content: &str,
    _wrapped_lines: &[String],
    cursor: usize,
    selection: Option<(usize, usize)>,
    is_focused: bool,
    width: usize,
    msg_ranges: &[(bool, usize, usize)],
    theme: &crate::ui::theme::Theme,
) -> Text<'static>
```

**Description:**
Renders a Markdown string into a styled `Text` widget, applying specific formatting for user/assistant roles, code blocks, and headers based on the provided theme. It handles cursor highlighting and text selection visualization within the rendered output.

**Parameters:**
- `content` — The raw Markdown content to be rendered.
- `_wrapped_lines` — A slice of pre-wrapped strings (unused in this implementation).
- `cursor` — The byte index position of the current cursor for highlighting.
- `selection` — An optional range of indices representing selected text.
- `is_focused` — Boolean indicating if the widget currently has keyboard focus.
- `width` — The maximum width constraint for wrapping lines.
- `msg_ranges` — A slice of tuples defining message boundaries and roles (user vs assistant) to apply appropriate styling labels.
- `theme` — The UI theme object providing styles for text, code, headers, and selection states.

**Returns:**
A `Text<'static>` containing the fully styled lines ready for display in a terminal or TUI interface.

**Example:**
```rs
// Render Markdown with specific role ranges (true=user) and cursor at 50
let rendered = render_markdown_with_selection(
    "# Hello\nUSER: How are you?",
    &[],
    50,
    Some((10, 20)),
    true,
    80,
    &[(false, 0, 6), (true, 7, 24)], // Roles for the content
    theme,
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LineKind](LineKind.md)
- [annotate_and_wrap](annotate_and_wrap.md)
<!-- OMEN:SEE_ALSO:END -->
