## RenderModel

**Syntax:**
```rs
struct RenderModel {
    lines: Vec<RenderLine>,
}
```

**Description:**
Represents the structured data model for rendered markdown content, containing a sequence of processed lines.

**Parameters:**
- `lines` — A vector containing all individual rendered line components (`RenderLine`).

**Example:**
```rs
let model = RenderModel {
    lines: vec![/* ... */],
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [RenderLine](RenderLine.md)
- [LineKind](LineKind.md)
- [StyledChar](StyledChar.md)
- [plain_text](plain_text.md)
- [StyleSet](StyleSet.md)
- [ListState](ListState.md)
- [ItemState](ItemState.md)
- [FootnoteState](FootnoteState.md)
<!-- OMEN:SEE_ALSO:END -->
