## get_raw_pos_from_visual

**Syntax:**
```rs
get_raw_pos_from_visual(content: &str, visual_line: usize, visual_col: usize, width: usize) -> usize
```

**Description:**
Calculates the raw character index (byte offset count) in the source content that corresponds to a specific column position on a given line within a defined text width. This function accounts for variable-width Unicode characters.

**Parameters:**
- `content` — The full source string content being analyzed.
- `visual_line` — The zero-based index of the line (row) to check.
- `visual_col` — The zero-based column index within that specific line.
- `width` — The effective character width used for layout calculation.

**Returns:**
The raw source index (`usize`) corresponding to the specified visual position, or the total content length if the position cannot be determined.

**Example:**
```rs
// Assuming 'content' contains text and a specific line is targeted:
let pos = get_raw_pos_from_visual(content, 1, 5, 80);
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
