## StyledChar

**Syntax:**
```rs
struct StyledChar {
    ch: char,
    style: Style,
    source_idx: usize,
}
```

**Description:**
Represents a character along with its associated formatting style and original source position. This struct is used internally when processing styled Markdown content.

**Fields:**
- `ch` — The actual Unicode character represented by this structure instance.
- `style` — The styling information (e.g., bold, italic) applied to the character.
- `source_idx` — The zero-based index of this character within its original source text.

**Example:**
```rs
let charInstance = StyledChar { 
    ch: 'A', 
    style: Style::Bold, 
    source_idx: 10 
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LineKind](LineKind.md)
- [RenderLine](RenderLine.md)
- [plain_text](plain_text.md)
- [RenderModel](RenderModel.md)
- [StyleSet](StyleSet.md)
- [ListState](ListState.md)
- [ItemState](ItemState.md)
- [FootnoteState](FootnoteState.md)
<!-- OMEN:SEE_ALSO:END -->
