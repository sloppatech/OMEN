## table_natural_widths

**Syntax:**
```rs
table_natural_widths(table: &TableBuilder, col_count: usize) -> Vec<usize>
```

**Description:**
Calculates the minimum natural width required for each column in a markdown table based on its content. The resulting vector contains the maximum character width found across all rows for that respective column.

**Parameters:**
- `table` — A reference to the `TableBuilder` containing the full structure of the markdown table (rows and cells).
- `col_count` — The total number of columns expected in the table structure.

**Returns:**
A `Vec<usize>` where each element represents the calculated natural width for a column, measured in character units.

**Example:**
```rs
// Assuming 'builder' is initialized and populated with rows/cells
let widths = table_natural_widths(&builder, 3); // Returns [width_col1, width_col2, width_col3]
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [TableBuilder](TableBuilder.md)
- [LineKind](LineKind.md)
- [StyledChar](StyledChar.md)
- [RenderLine](RenderLine.md)
- [plain_text](plain_text.md)
- [RenderModel](RenderModel.md)
- [StyleSet](StyleSet.md)
- [ListState](ListState.md)
<!-- OMEN:SEE_ALSO:END -->
