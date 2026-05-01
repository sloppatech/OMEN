## render_markdown_with_selection

**Syntax:**
```rs
fn render_markdown_with_selection(
    &self,
    content: &str,
    _wrapped_lines: &[String],
    cursor: usize,
    selection: Option<(usize, usize)>,
    is_focused: bool,
    width: usize,
    msg_ranges: &[(bool, usize, usize)],
) -> Text<'static>
```

**Description:**
Renders a Markdown string into a `Text` object with syntax highlighting, role-based styling (User vs. Assistant), and visual indicators for the cursor and text selection. It processes annotated lines to apply specific themes for code blocks, headers, and prose while respecting message boundaries defined in `msg_ranges`.

**Parameters:**
- `content` — The raw Markdown string content to be rendered.
- `_wrapped_lines` — A slice of pre-wrapped line strings (currently unused in this implementation).
- `cursor` — The character index position of the cursor within the content.
- `selection` — An optional tuple defining the start and end indices of a text selection; order is normalized automatically.
- `is_focused` — A boolean indicating if the widget currently has focus, determining whether to render the cursor block.
- `width` — The available width for rendering, used during initial line annotation and wrapping.
- `msg_ranges` — A slice of tuples defining message boundaries: `(is_user_role, start_index, end_index)`.

**Returns:**
A `Text<'static>` object containing a vector of styled lines representing the formatted Markdown.

**Example:**
```rs
// Renders a user message with code blocks and syntax highlighting
let text = draw_widget.render_markdown_with_selection(
    content,
    &wrapped_lines,
    cursor_index,
    Some((start_idx, end_idx)),
    true, // is_focused
    80,   // width
    &[ (true, 0, 50) ] // user msg range
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LineKind](LineKind.md)
- [annotate_and_wrap](annotate_and_wrap.md)
- [inline_char_styles](inline_char_styles.md)
- [block_prefix_info](block_prefix_info.md)
- [draw](draw.md)
- [draw_main_content](draw_main_content.md)
- [draw_center_content](draw_center_content.md)
- [draw_right_content](draw_right_content.md)
<!-- OMEN:SEE_ALSO:END -->
