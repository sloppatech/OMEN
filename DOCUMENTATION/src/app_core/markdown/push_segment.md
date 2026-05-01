## push_segment

**Syntax:**
```rs
push_segment(self: &mut Self, text: String, style: Style, start_char: usize, end_char: usize)
```

**Description:**
Appends a new segment of styled text to the current block's list of segments. This is typically used when processing marked-up content chunks.

**Parameters:**
- `text` — The raw string content for this segment.
- `style` — The styling associated with the provided text (e.g., bold, italic).
- `start_char` — The starting index of this segment within the original source material.
- `end_char` — The ending index of this segment within the original source material.

**Example:**
```rs
// Assuming 'self' refers to a document builder object
self.push_segment("Hello".to_string(), Style::Bold, 0, 5);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Segment](Segment.md)
- [LineKind](LineKind.md)
- [StyledChar](StyledChar.md)
- [RenderLine](RenderLine.md)
- [plain_text](plain_text.md)
- [RenderModel](RenderModel.md)
- [StyleSet](StyleSet.md)
- [ListState](ListState.md)
<!-- OMEN:SEE_ALSO:END -->
