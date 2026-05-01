## VisualRow

**Syntax:**
```rs
struct VisualRow {
    line_index: usize,
    start: usize,
    end: usize,
}
```

**Description:**
Represents a single visible row within the editor buffer, mapping visual content to document line numbers and character ranges.

**Example:**
```rs
let row = VisualRow {
    line_index: 5,
    start: 0,
    end: 42,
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
- [VisibleLine](VisibleLine.md)
<!-- OMEN:SEE_ALSO:END -->
