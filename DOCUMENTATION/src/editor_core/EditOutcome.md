## EditOutcome

**Syntax:**
```rs
pub enum EditOutcome {
    Unchanged,
    Changed,
}
```

**Description:**
An enumeration representing the result status of an edit operation performed by the editor core.

**Example:**
```rs
match outcome {
    EditOutcome::Unchanged => println!("No edits were made."),
    EditOutcome::Changed   => println!("The document was modified."),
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
