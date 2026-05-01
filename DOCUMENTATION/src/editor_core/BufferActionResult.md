## BufferActionResult

**Syntax:**
```rs
pub enum BufferActionResult {
    Unchanged,
    Changed,
}
```

**Description:**
Represents the outcome of an attempt to modify a text buffer. It indicates whether the editor's content state was modified by the operation or remained the same.

**Parameters:**
None (Enumeration type).

**Example:**
```rs
// Determine if the save operation resulted in changes
match result {
    BufferActionResult::Unchanged => println!("No modifications detected."),
    BufferActionResult::Changed => println!("Buffer has been updated."),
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
