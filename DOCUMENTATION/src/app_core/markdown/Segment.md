## Segment

**Syntax:**
```rs
struct Segment {
    text: String,
    style: Style,
    source_start: usize,
    source_end: usize,
}
```

**Description:**
Represents a distinct segment of content extracted from a source document, containing its text, associated style, and location within the original source.

**Parameters:**
- `text` — The plain string content of this segment.
- `style` — The formatting or styling applied to the text (of type `Style`).
- `source_start` — The starting byte index of the segment in the source document.
- `source_end` — The ending byte index of the segment in the source document.

**Example:**
```rs
// Creating a new segment from content and indices
let mySegment = Segment {
    text: "Hello".to_string(),
    style: Style::Normal,
    source_start: 10,
    source_end: 15,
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
