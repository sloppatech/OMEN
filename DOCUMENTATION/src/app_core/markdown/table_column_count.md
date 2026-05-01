## table_column_count

**Syntax:**
```rs
fn table_column_count(table: &TableBuilder) -> usize
```

**Description:**
Calculates the effective number of columns required for a `TableBuilder` instance. This count is determined by finding the maximum length of any row, or using the explicit column count defined by alignments if that value is greater.

**Parameters:**
- `table`: A reference to the `TableBuilder` object containing the table data and structural definitions.

**Returns:**
A `usize` representing the minimum required number of columns for the table structure.

**Example:**
```rs
let builder = TableBuilder::new();
// Assume rows are added...
let count = table_column_count(&builder); // Returns the max column count found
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
