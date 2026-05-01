## EditRecord

**Syntax:**
```rs
struct EditRecord {
    delta: TextDelta,
    inverse: TextDelta,
    before_cursor: Cursor,
    before_extra_cursors: Vec<Cursor>,
    after_cursor: Cursor,
    after_extra_cursors: Vec<Cursor>,
}
```

**Description:**
Represents a single edit operation within the editor core, storing both forward and inverse text changes along with cursor state transitions. It captures the document's cursor positions before and after an edit to support undo/redo functionality accurately.

**Parameters:**
- `delta` — The transformation applied to the text content during the edit.
- `inverse` — The reverse transformation required to revert the text change.
- `before_cursor` — The position of the primary caret prior to the operation.
- `before_extra_cursors` — A list of additional cursor positions before the operation.
- `after_cursor` — The new position of the primary caret following the operation.
- `after_extra_cursors` — A list of additional cursor positions after the operation.

**Returns:**
None (This is a data structure definition, not a function).

**Example:**
```rs
// Creating an EditRecord to store state before performing an insertion
let record = EditRecord {
    delta: TextDelta::new_insert("Hello"),
    inverse: TextDelta::new_delete(5),
    before_cursor: Cursor::new(0),
    before_extra_cursors: vec![],
    after_cursor: Cursor::new(5),
    after_extra_cursors: vec![],
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Cursor](Cursor.md)
- [TextDelta](TextDelta.md)
- [EditorBuffer](EditorBuffer.md)
- [Position](Position.md)
- [PendingEditGroup](PendingEditGroup.md)
- [EditKind](EditKind.md)
- [VisibleLine](VisibleLine.md)
- [VisualRow](VisualRow.md)
<!-- OMEN:SEE_ALSO:END -->
