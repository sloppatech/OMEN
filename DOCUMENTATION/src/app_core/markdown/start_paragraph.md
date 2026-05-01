## start_paragraph

**Syntax:**
```rs
fn start_paragraph(&mut self, source_idx: usize)
```

**Description:**
Initializes a new prose block within the markdown document being processed, ensuring that no existing blocks or tables are currently pending.

**Parameters:**
- `source_idx` — The starting index in the source content used to determine initial block prefixes.

**Example:**
```rs
// Called when processing content and needing to start a new prose paragraph.
self.start_paragraph(current_source_index);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LineKind](LineKind.md)
- [PendingBlock](PendingBlock.md)
- [new](new.md)
- [block_prefix](block_prefix.md)
- [StyledChar](StyledChar.md)
- [RenderLine](RenderLine.md)
- [plain_text](plain_text.md)
- [RenderModel](RenderModel.md)
<!-- OMEN:SEE_ALSO:END -->
