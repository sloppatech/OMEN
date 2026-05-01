## Cursor

**Syntax:**
```rs
pub struct Cursor {
    pub x: usize,
    pub y: usize,
    pub desired_x: usize,
    pub selection_anchor: Option<Position>,
}
```

**Description:**
Represents the state of the cursor within the editor core. Tracks current coordinates (`x`, `y`), preferred column position (`desired_x`), and an optional anchor for text selection operations.

**Example:**
```rs
let mut cursor = Cursor { 
    x: 0, 
    y: 0, 
    desired_x: 0, 
    selection_anchor: None 
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Position](Position.md)
- [EditorBuffer](EditorBuffer.md)
- [EditRecord](EditRecord.md)
- [PendingEditGroup](PendingEditGroup.md)
- [TextDelta](TextDelta.md)
- [EditKind](EditKind.md)
- [VisibleLine](VisibleLine.md)
- [VisualRow](VisualRow.md)
<!-- OMEN:SEE_ALSO:END -->
