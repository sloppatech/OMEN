## Position

**Syntax:**
```rs
pub struct Position {
    pub x: usize,
    pub y: usize,
}
```

**Description:**
Represents a coordinate pair within the editor grid, where `x` denotes the column and `y` denotes the row. Both components are stored as unsigned integers (`usize`).

**Parameters:**
- `x` — The horizontal coordinate (column index).
- `y` — The vertical coordinate (row index).

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EditorBuffer](EditorBuffer.md)
- [Cursor](Cursor.md)
- [EditRecord](EditRecord.md)
- [PendingEditGroup](PendingEditGroup.md)
- [TextDelta](TextDelta.md)
- [EditKind](EditKind.md)
- [VisibleLine](VisibleLine.md)
- [VisualRow](VisualRow.md)
<!-- OMEN:SEE_ALSO:END -->
