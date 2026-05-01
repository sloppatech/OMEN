## end_tag

**Syntax:**
```rs
fn end_tag(&mut self, tag: TagEnd)
```

**Description:**
Processes the closing of markdown elements (both block and inline tags), managing state transitions, flushing buffered content, and adjusting internal counters based on the specific ending tag encountered.

**Parameters:**
- `tag`: The type of ending tag that was processed (`TagEnd`).

**Returns:**
None

**Example:**
```rs
// Called when a markdown parser hits the end marker for an element.
self.end_tag(TagEnd::Paragraph);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [push_segment](push_segment.md)
- [flush_block](flush_block.md)
- [flush_table](flush_table.md)
- [current_inline_style](current_inline_style.md)
- [current_block_len](current_block_len.md)
- [LineKind](LineKind.md)
- [StyledChar](StyledChar.md)
- [RenderLine](RenderLine.md)
<!-- OMEN:SEE_ALSO:END -->
