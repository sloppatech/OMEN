## get_visual_pos

**Syntax:**
```rs
fn get_visual_pos(content: &str, raw_pos: usize, width: usize) -> (usize, usize)
```

**Description:**
Calculates the visual line index and column index corresponding to a given character position within the provided content, respecting the specified display width.

**Parameters:**
- `content` — The complete string content being displayed.
- `raw_pos` — The zero-based character index (offset) in the original content string.
- `width` — The maximum visual width of the text area; used to wrap lines.

**Returns:**
A tuple `(line, col)` where `line` is the 0-based line number and `col` is the 0-based column within that line.

**Example:**
```rs
// Assuming content = "Hello World" and width = 10
let pos = get_visual_pos("Hello World", 7, 10); // raw_pos points to 'o' in World
// Result would be (1, 2) -> Line 1, Column 2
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
