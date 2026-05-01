## format\_table\_row

**Syntax:**
```rs
fn format_table_row(row: &[String], widths: &[usize], alignments: &[Alignment]) -> String
```

**Description:**
Formats a given row of data into a single string representation suitable for use in markdown tables, respecting specified column widths and text alignments.

**Parameters:**
- `row` — A slice containing the strings that represent the cells for the current table row.
- `widths` — A slice of unsigned integers specifying the exact character width required for each corresponding cell.
- `alignments` — A slice indicating the desired alignment (e.g., Left, Center, Right) for each column's content.

**Returns:**
A string containing the fully formatted markdown table row, including vertical separators (`│`).

**Example:**
```rs
let row = vec!["Header 1".to_string(), "Header 2".to_string()];
let widths = vec![10, 5];
let alignments = vec![Alignment::Center, Alignment::Left];
format_table_row(&row, &widths, &alignments)
// Returns: | [Centered Header 1] | [Left Header 2] | (with appropriate padding/separators)
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [pad_cell](pad_cell.md)
- [LineKind](LineKind.md)
- [StyledChar](StyledChar.md)
- [RenderLine](RenderLine.md)
- [plain_text](plain_text.md)
- [RenderModel](RenderModel.md)
- [StyleSet](StyleSet.md)
<!-- OMEN:SEE_ALSO:END -->
