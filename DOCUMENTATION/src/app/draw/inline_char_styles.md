## inline_char_styles

**Syntax:**
```rs
pub fn inline_char_styles(
    chars: &[char],
    base: Style,
    code_style: Style,
    bold_style: Style,
    italic_style: Style,
) -> Vec<Option<Style>>
```

**Description:**
Analyzes a slice of characters to identify Markdown-style inline formatting markers (` for code, ** for bold, and * for italics). It returns a vector where each element corresponds to an input character; if the character is part of a recognized style range (excluding the markers themselves), it contains the appropriate `Style`, otherwise it is `None`.

**Parameters:**
- `chars` — The sequence of characters to parse.
- `base` — The default style applied to all characters initially, overridden for formatted ranges.
- `code_style` — The style assigned to text enclosed in single backticks (`` ` ``).
- `bold_style` — The style assigned to text enclosed in double asterisks (`**`).
- `italic_style` — The style assigned to text enclosed in single asterisks (`*`) that are not part of a bold sequence.

**Returns:**
A vector of `Option<Style>` with the same length as `chars`. Elements corresponding to formatting markers and non-formatted text resolve to `None`, while elements inside formatted ranges resolve to the specific style type (code, bold, or italic).

**Example:**
```rs
// Input: "Hello **world**" with base=Text, bold_style=Bold
// Output: [None, None, None, None, None, None, Some(Bold), Some(Bold), Some(Bold), Some(Bold), Some(Bold), None, None]
let styles = inline_char_styles(
    &"Hello **world**".chars().collect::<Vec<_>>(),
    base_style,
    code_style,
    bold_style,
    italic_style,
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LineKind](LineKind.md)
- [draw](draw.md)
- [draw_main_content](draw_main_content.md)
- [draw_center_content](draw_center_content.md)
- [draw_right_content](draw_right_content.md)
- [draw_overlays](draw_overlays.md)
- [draw_tool_prompt](draw_tool_prompt.md)
- [draw_unload_prompt](draw_unload_prompt.md)
<!-- OMEN:SEE_ALSO:END -->
