## InlineState

**Syntax:**
```rs
struct InlineState {
    emphasis: usize,
    strong: usize,
    strike: usize,
    link: usize,
}
```

**Description:**
A structure used to track the current nesting level for various inline formatting elements (e.g., emphasis, links) while parsing Markdown content. Each field stores a counter representing how many open tags of that type are currently active.

**Parameters:**
N/A

**Returns:**
N/A

**Example:**
```rs
let state = InlineState {
    emphasis: 1, // Currently inside one emphasis tag (e.g., *italic*)
    strong: 0,   // Not currently inside a strong tag
    strike: 2,   // Nested within two strike tags
    link: 1,     // Inside one link tag
};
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
