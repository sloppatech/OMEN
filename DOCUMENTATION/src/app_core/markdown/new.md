## new

**Syntax:**
```rs
fn new(width: usize, styles: StyleSet) -> Self
```

**Description:**
Initializes a new instance of the markdown processor state with specified dimensions and styling rules.

**Parameters:**
- `width` — The maximum width available for rendering content in pixels or characters.
- `styles` — A set defining the allowed formatting styles (e.g., headings, lists).

**Returns:**
A fully initialized instance of the markdown processor state (`Self`).

**Example:**
```rs
let processor = MarkdownProcessor::new(80, StyleSet::default());
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [StyleSet](StyleSet.md)
- [InlineState](InlineState.md)
- [LineKind](LineKind.md)
- [StyledChar](StyledChar.md)
- [RenderLine](RenderLine.md)
- [plain_text](plain_text.md)
- [RenderModel](RenderModel.md)
- [ListState](ListState.md)
<!-- OMEN:SEE_ALSO:END -->
