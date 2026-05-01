## EditorBuffer

**Syntax:**
```rs
pub struct EditorBuffer {
    lines: Vec<String>,
    pub cursor: Cursor,
    pub extra_cursors: Vec<Cursor>,
    pub scroll_x: usize,
    pub scroll_y: usize,
    pending_group: Option<PendingEditGroup>,
    undo_stack: Vec<EditRecord>,
    redo_stack: Vec<EditRecord>,
}
```

**Description:**
Represents the mutable state of an editor instance, managing text content, cursor positions, viewport scrolling, and history stacks for undo/redo operations.

**Parameters:**
- `lines` — Internal vector containing the document's text lines as strings.
- `cursor` — The primary caret position tracking current input location.
- `extra_cursors` — A list of additional active cursors for multi-cursor editing modes.
- `scroll_x` — Horizontal scroll offset of the viewport in character units.
- `scroll_y` — Vertical scroll offset of the viewport in line units.
- `pending_group` — An optional transaction group currently being built to batch edits atomically.
- `undo_stack` — History of completed edit records allowing user to revert actions.
- `redo_stack` — History of reverted edit records allowing user to restore previous states.

**Example:**
```rs
// Initialize a new editor buffer with default empty state
let mut buffer = EditorBuffer::new();
buffer.cursor.x = 5; // Move primary cursor to column 5
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Cursor](Cursor.md)
- [EditRecord](EditRecord.md)
- [PendingEditGroup](PendingEditGroup.md)
- [Position](Position.md)
- [TextDelta](TextDelta.md)
- [EditKind](EditKind.md)
- [VisibleLine](VisibleLine.md)
- [VisualRow](VisualRow.md)
<!-- OMEN:SEE_ALSO:END -->
