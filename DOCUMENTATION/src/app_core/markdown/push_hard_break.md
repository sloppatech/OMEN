## push_hard_break

**Syntax:**
```rs
fn push_hard_break(&mut self, source_idx: usize)
```

**Description:**
Inserts a hard line break (`\n`) into the current markdown block at the specified source index. This forces content separation without starting a new paragraph block.

**Parameters:**
- `source_idx` — The zero-based index in the source text where the hard break should be inserted.

**Example:**
```rs
// Inserts a line break after processing content up to this index.
self.push_hard_break(current_index);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Segment](Segment.md)
- [ensure_paragraph](ensure_paragraph.md)
- [current_inline_style](current_inline_style.md)
- [LineKind](LineKind.md)
- [StyledChar](StyledChar.md)
- [RenderLine](RenderLine.md)
- [plain_text](plain_text.md)
- [RenderModel](RenderModel.md)
<!-- OMEN:SEE_ALSO:END -->
