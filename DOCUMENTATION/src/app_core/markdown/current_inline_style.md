## current_inline_style

**Syntax:**
```rs
fn current_inline_style(&self) -> Style
```

**Description:**
Aggregates all active inline formatting modifiers (bold, italic, strikethrough, linking) from the current context into a single `Style` object.

**Returns:**
A `Style` struct that represents the combined formatting applied to text content.

**Example:**
```rs
let style = markdown_state.current_inline_style();
// Use 'style' when rendering or applying formatting rules.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LineKind](LineKind.md)
- [StyledChar](StyledChar.md)
- [RenderLine](RenderLine.md)
- [plain_text](plain_text.md)
- [RenderModel](RenderModel.md)
- [StyleSet](StyleSet.md)
- [ListState](ListState.md)
- [ItemState](ItemState.md)
<!-- OMEN:SEE_ALSO:END -->
