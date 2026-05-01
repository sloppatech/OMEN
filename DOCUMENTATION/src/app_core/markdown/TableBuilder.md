## TableBuilder

**Syntax:**
```rs
struct TableBuilder { ... }
```

**Description:**
Manages the intermediate state and construction logic necessary for building a Markdown-formatted table structure incrementally.

**Parameters:**
- `alignments` — A vector defining the text alignment for each column in the table (e.g., left, center, right).
- `rows` — The fully constructed history of rows within the table.
- `current_row` — Tracks the cells currently being assembled for the row that is actively being built.
- `current_cell` — Holds the content of the cell currently being processed or placed into the row buffer.
- `saw_table_head_end` — A boolean flag indicating whether the table header section has been passed and concluded during parsing.
- `anchor` — An index used to anchor the current position within the data structure, often referencing a specific column or cell boundary.

**Example:**
```rs
let mut builder = TableBuilder { 
    alignments: vec![Alignment::Left], 
    rows: Vec::new(), 
    current_row: Vec::new(), 
    current_cell: String::new(), 
    saw_table_head_end: false, 
    anchor: 0 
};
// Use builder methods (omitted) to populate data.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LineKind](LineKind.md)
- [StyledChar](StyledChar.md)
- [RenderLine](RenderLine.md)
- [plain_text](plain_text.md)
- [RenderModel](RenderModel.md)
- [StyleSet](StyleSet.md)
- [ListState](ListState.md)
- [ItemState](ItemState.md)
<!-- OMEN:SEE_ALSO:END -->
