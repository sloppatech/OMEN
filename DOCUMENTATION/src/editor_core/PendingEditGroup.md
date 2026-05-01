## PendingEditGroup

**Syntax:**
```rs
struct PendingEditGroup {
    before_text: String,
    before_cursor: Cursor,
    before_extra_cursors: Vec<Cursor>,
    kind: EditKind,
    timestamp: Instant,
}
```

**Description:**
Represents a group of edits pending finalization, storing the editor's state prior to the operation. It captures text content, cursor positions, and metadata required for undo operations or transaction grouping.

**Parameters:**
- `before_text` — The complete text content of the editor before the edit occurred.
- `before_cursor` — The primary cursor position in the buffer before the edit.
- `before_extra_cursors` — A vector of additional active cursor positions (for multi-cursor editing) prior to the change.
- `kind` — An enum identifying the specific type or category of the edit operation being grouped.
- `timestamp` — The precise moment (`Instant`) when the edit group was initiated.

**Example:**
```rs
// Capturing state before a batch paste operation
let group = PendingEditGroup {
    before_text: editor.get_text().clone(),
    before_cursor: editor.cursor_pos(),
    before_extra_cursors: editor.extra_cursors().to_vec(),
    kind: EditKind::Paste,
    timestamp: Instant::now(),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Cursor](Cursor.md)
- [EditKind](EditKind.md)
- [EditorBuffer](EditorBuffer.md)
- [Position](Position.md)
- [EditRecord](EditRecord.md)
- [TextDelta](TextDelta.md)
- [VisibleLine](VisibleLine.md)
- [VisualRow](VisualRow.md)
<!-- OMEN:SEE_ALSO:END -->
