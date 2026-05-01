## EditEvent

**Syntax:**
```rs
pub enum EditEvent {
    InsertChar(char),
    InsertTab(usize),
    InsertNewline,
    Backspace,
    Delete,
    DeleteWordLeft,
    DeleteWordRight,
    ReplaceSelectionOrInsert(String),
    ReplaceAll { query: String, replacement: String },
    CutLine,
}
```

**Description:**
Represents distinct user actions and programmatic commands that modify the editor content. Each variant encapsulates a specific edit operation along with its associated data parameters.

**Parameters:**
- `char` — The character to insert (`InsertChar`).
- `usize` — The number of spaces equivalent to a tab stop (`InsertTab`).
- `String` — The text string used for replacement or insertion operations.
- `query: String` — The search pattern in the replace-all operation.
- `replacement: String` — The target string to insert during a replace-all operation.

**Returns:**
(Not applicable; this is an enumeration type).

**Example:**
```rs
// Simulating a backspace event handling
match edit_event {
    EditEvent::Backspace => perform_backspace(),
    EditEvent::InsertChar(c) => insert_character(c),
    _ => handle_other_events(edit_event),
}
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
