## NavigationAction

**Syntax:**
```rs
pub enum NavigationAction {
    MoveLeft { selecting: bool },
    MoveRight { selecting: bool },
    MoveUp { selecting: bool },
    MoveDown { selecting: bool },
    WordLeft { selecting: bool },
    WordRight { selecting: bool },
    LineStart { selecting: bool },
    LineEnd { selecting: bool },
    PageUp { selecting: bool },
    PageDown { selecting: bool },
}
```

**Description:**
Represents a navigation command within the editor core, specifying both the direction of movement and whether the action should extend a text selection.

**Parameters:**
- `selecting` — A boolean flag indicating if the cursor movement should also update the current selection range (`true`) or simply move the caret (`false`).

**Example:**
```rs
// Initiate a rightward word jump without extending the selection
let action = NavigationAction::WordRight { selecting: false };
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
