## format\_table\_border

**Syntax:**
```rs
format_table_border(widths: &[usize], left: char, join: char, right: char) -> String
```

**Description:**
Generates a string representing the top or bottom border of a markdown table using specified character widths. The width calculation accounts for padding and joining characters.

**Parameters:**
- `widths` — A slice of integers specifying the required character widths for each column in the table.
- `left` — The character used to start the entire border string (e.g., `|`).
- `join` — The character used to join intermediate columns (e.g., `|`).
- `right` — The character used to terminate the border string after the last column (e.g., `|`).

**Returns:**
A `String` containing the constructed table border line.

**Example:**
```rs
// Creates a border for three columns with widths 5, 10, and 3.
let widths = &[5, 10, 3];
let border = format_table_border(widths, '|', '|', '|');
// border will be: |-----------|------------|---
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [LineKind](LineKind.md)
- [StyledChar](StyledChar.md)
- [RenderLine](RenderLine.md)
- [plain_text](plain_text.md)
- [RenderModel](RenderModel.md)
- [StyleSet](StyleSet.md)
- [ListState](ListState.md)
<!-- OMEN:SEE_ALSO:END -->
