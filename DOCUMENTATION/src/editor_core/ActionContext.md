## ActionContext

**Syntax:**
```rs
pub struct ActionContext {
    pub wrap_width: usize,
    pub page_height: usize,
}
```

**Description:**
Holds layout metrics required by actions within the editor core, defining wrapping constraints and view dimensions.

**Example:**
```rs
let ctx = ActionContext {
    wrap_width: 80,
    page_height: 24,
};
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
