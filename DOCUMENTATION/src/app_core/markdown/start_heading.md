## start_heading

**Syntax:**
```rs
start_heading(level: u8, source_idx: usize)
```

**Description:**
Initializes a new block representing a Markdown heading of the specified `level`, using decorative prefixes (e.g., `━━ ` for level 1).

**Parameters:**
- `level` — The desired heading level (1 through 6). Levels above 2 use a generic prefix (`╌╌ `).
- `source_idx` — The starting index in the source document used to track the location of the heading.

**Example:**
```rs
// Start a level 2 heading at the current position
self.start_heading(2, 10);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LineKind](LineKind.md)
- [Segment](Segment.md)
- [PendingBlock](PendingBlock.md)
- [flush_block](flush_block.md)
- [base_prefix](base_prefix.md)
- [StyledChar](StyledChar.md)
- [RenderLine](RenderLine.md)
- [plain_text](plain_text.md)
<!-- OMEN:SEE_ALSO:END -->
