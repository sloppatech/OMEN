## push_soft_break

**Syntax:**
```rs
fn push_soft_break(&mut self, source_idx: usize)
```

**Description:**
Inserts a soft break segment into the current block's segments. The character inserted is a newline (`\n`) if the block is verbatim code, otherwise it is a space (` `).

**Parameters:**
- `source_idx` — The index in the source text where the soft break should be recorded.

**Example:**
```rs
// Called when transitioning between lines or elements within a code block.
self.push_soft_break(current_cursor_index);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Segment](Segment.md)
- [current_inline_style](current_inline_style.md)
- [LineKind](LineKind.md)
- [StyledChar](StyledChar.md)
- [RenderLine](RenderLine.md)
- [plain_text](plain_text.md)
- [RenderModel](RenderModel.md)
- [StyleSet](StyleSet.md)
<!-- OMEN:SEE_ALSO:END -->
