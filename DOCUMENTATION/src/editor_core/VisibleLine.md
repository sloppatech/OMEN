## VisibleLine

**Syntax:**
```rs
pub struct VisibleLine {
    pub text: String,
    pub selection: Option<(usize, usize)>,
    pub secondary_cursor_columns: Vec<usize>,
}
```

**Description:**
Represents a single visible line in the editor with optional cursor and selection information. Used to track the state of individual lines including text content and cursor positions.

**Fields:**
- `text` — The string content displayed on this line.
- `selection` — Optional pair containing (start, end) column indices for selected text; None if no selection exists.
- `secondary_cursor_columns` — Vector of column positions representing secondary cursor locations on this line.

**Example:**
```rs
// Create a visible line with a selection range
let line = VisibleLine {
    text: "Hello World".to_string(),
    selection: Some((0, 5)), // selects "Hello"
    secondary_cursor_columns: vec![10],
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EditorBuffer](EditorBuffer.md)
- [Cursor](Cursor.md)
- [Position](Position.md)
- [EditRecord](EditRecord.md)
- [PendingEditGroup](PendingEditGroup.md)
- [TextDelta](TextDelta.md)
- [EditKind](EditKind.md)
- [VisualRow](VisualRow.md)
<!-- OMEN:SEE_ALSO:END -->
