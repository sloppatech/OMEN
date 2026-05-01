## ensure_paragraph

**Syntax:**
```rs
ensure_paragraph(source_idx: usize)
```

**Description:**
Checks if the current output stream lacks an active paragraph block or table; if so, it initializes a new paragraph starting at the given source index.

**Parameters:**
- `source_idx` — The index within the source content where the new paragraph should logically begin.

**Example:**
```rs
// Called when content starts and no prior block has been written.
self.ensure_paragraph(0);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [start_paragraph](start_paragraph.md)
- [LineKind](LineKind.md)
- [StyledChar](StyledChar.md)
- [RenderLine](RenderLine.md)
- [plain_text](plain_text.md)
- [RenderModel](RenderModel.md)
- [StyleSet](StyleSet.md)
- [ListState](ListState.md)
<!-- OMEN:SEE_ALSO:END -->
