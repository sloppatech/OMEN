## rendered_line_count

**Syntax:**
```rs
fn rendered_line_count(text: &str, width: usize) -> usize
```

**Description:**
Calculates the number of lines that a given string will occupy when rendered within a specified character width. This is useful for layout calculations in markdown rendering.

**Parameters:**
- `text` — The input string content to analyze.
- `width` — The maximum display width (number of characters) available for the text.

**Returns:**
The total number of lines required to display the provided text at the given width.

**Example:**
```rs
let text = "Hello world!\nThis is a test.";
// Will count 2 lines, assuming width >= 10
let count = rendered_line_count(text, 10); // count is 2
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [build_model](build_model.md)
- [LineKind](LineKind.md)
- [StyledChar](StyledChar.md)
- [RenderLine](RenderLine.md)
- [plain_text](plain_text.md)
- [RenderModel](RenderModel.md)
- [StyleSet](StyleSet.md)
- [ListState](ListState.md)
<!-- OMEN:SEE_ALSO:END -->
