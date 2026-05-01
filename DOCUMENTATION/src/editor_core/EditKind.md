## EditKind

**Syntax:**
```rs
pub enum EditKind {
    Insert,
    Delete,
    Structural,
}
```

**Description:**
Defines the type of edit operation performed on the document structure. It categorizes changes as insertions, deletions, or structural modifications.

**Parameters:**
None (Enumeration definition).

**Example:**
```rs
// Usage example in a match statement
match kind {
    EditKind::Insert => { /* handle insertion */ },
    EditKind::Delete => { /* handle deletion */ },
    EditKind::Structural => { /* handle structural change */ },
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
- [VisibleLine](VisibleLine.md)
- [VisualRow](VisualRow.md)
<!-- OMEN:SEE_ALSO:END -->
