## TextDelta

**Syntax:**
```rs
struct TextDelta {
    start: Position,
    deleted: String,
    inserted: String,
}
```

**Description:**
Represents a delta of text changes relative to a specific position within the editor. It tracks the starting location and the content removed or added during an edit operation.

**Example:**
```rs
let delta = TextDelta {
    start: Position::new(0, 10),
    deleted: String::from("old"),
    inserted: String::from("new"),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Position](Position.md)
- [EditorBuffer](EditorBuffer.md)
- [Cursor](Cursor.md)
- [EditRecord](EditRecord.md)
- [PendingEditGroup](PendingEditGroup.md)
- [EditKind](EditKind.md)
- [VisibleLine](VisibleLine.md)
- [VisualRow](VisualRow.md)
<!-- OMEN:SEE_ALSO:END -->
