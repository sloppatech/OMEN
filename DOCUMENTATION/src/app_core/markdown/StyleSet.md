## StyleSet

**Syntax:**
```rs
struct StyleSet {
    prose: Style,
    code_block: Style,
    code_inline: Style,
    header: Style,
    quote: Style,
    link: Style,
    rule: Style,
    footnote: Style,
}
```

**Description:**
A container structure that holds the specific styling definitions for various Markdown components used throughout the application. It ensures consistency by grouping all required style presets in one place.

**Parameters:**
N/A (This is a data structure definition.)

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LineKind](LineKind.md)
- [StyledChar](StyledChar.md)
- [RenderLine](RenderLine.md)
- [plain_text](plain_text.md)
- [RenderModel](RenderModel.md)
- [ListState](ListState.md)
- [ItemState](ItemState.md)
- [FootnoteState](FootnoteState.md)
<!-- OMEN:SEE_ALSO:END -->
