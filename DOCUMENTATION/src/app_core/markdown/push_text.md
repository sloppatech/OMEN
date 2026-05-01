## push_text

**Syntax:**
```rs
fn push_text(&mut self, text: &str, start_char: usize, end_char: usize)
```

**Description:**
Appends a given string segment of text to the current Markdown structure at specified character indices. This function ensures proper paragraph context before insertion.

**Parameters:**
- `text` — The plain text content that is being pushed into the document.
- `start_char` — The starting character index in the overall document where this text should appear.
- `end_char` — The ending character index in the overall document where this text segment ends.

**Example:**
```rs
// Pushes "Hello" at character 0, and " World" immediately after it (at char 5).
self.push_text("Hello", 0, 5);
self.push_text(" World", 5, 11);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [push_segment](push_segment.md)
- [ensure_paragraph](ensure_paragraph.md)
- [current_inline_style](current_inline_style.md)
- [LineKind](LineKind.md)
- [StyledChar](StyledChar.md)
- [RenderLine](RenderLine.md)
- [plain_text](plain_text.md)
- [RenderModel](RenderModel.md)
<!-- OMEN:SEE_ALSO:END -->
