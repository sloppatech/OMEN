## fit_table_widths

**Syntax:**
```rs
fn fit_table_widths(natural_widths: &[usize], available_total: usize) -> Vec<usize>
```

**Description:**
Calculates adjusted column widths for a markdown table, ensuring that the sum of the new widths meets or exceeds the minimum available total while respecting natural content sizes.

**Parameters:**
- `natural_widths`: A slice containing the initially calculated width (in characters) for each column based on its content.
- `available_total`: The minimum total width (in characters) that the table must occupy, typically determined by surrounding elements or layout constraints.

**Returns:**
A vector of adjusted widths (`Vec<usize>`) corresponding to the input columns, where the sum is maximized up to `available_total`.

**Example:**
```rs
// Example: 3 columns with natural widths [10, 5, 2]. Available space must be at least 20.
let widths = fit_table_widths(&[10, 5, 2], 20); // Returns e.g., [10, 7, 3] (sum=20)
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
