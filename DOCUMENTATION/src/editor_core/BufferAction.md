## BufferAction

**Syntax:**
```rs
pub enum BufferAction {
    Edit(EditEvent),
    Navigate(NavigationAction),
    Undo,
    Redo,
}
```

**Description:**
Represents actions performed on the editor buffer. Distinguishes between text modification events, navigation movements, and history operations.

**Example:**
```rs
match action {
    BufferAction::Edit(event) => handle_edit(event),
    BufferAction::Navigate(nav) => move_cursor(nav),
    BufferAction::Undo => undo_last_change(),
    BufferAction::Redo => redo_last_change(),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EditEvent](EditEvent.md)
- [NavigationAction](NavigationAction.md)
- [EditorBuffer](EditorBuffer.md)
- [Cursor](Cursor.md)
- [Position](Position.md)
- [EditRecord](EditRecord.md)
- [PendingEditGroup](PendingEditGroup.md)
- [TextDelta](TextDelta.md)
<!-- OMEN:SEE_ALSO:END -->
