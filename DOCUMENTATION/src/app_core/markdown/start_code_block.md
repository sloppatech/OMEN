## start_code_block

**Syntax:**
```rs
fn start_code_block(&mut self, kind: CodeBlockKind<'_>, source_idx: usize)
```

**Description:**
Initializes the current block as a fenced code block marker. This sets up the necessary prefix and structure for subsequent line processing within the code fence.

**Parameters:**
- `kind` — The type of code block (e.g., language-specific or generic).
- `source_idx` — The starting index in the source text where this code block begins.

**Example:**
```rs
// Assume self is initialized and markdown has been processed up to a certain point.
self.start_code_block(CodeBlockKind::Fenced("rust"), 100);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LineKind](LineKind.md)
- [Segment](Segment.md)
- [PendingBlock](PendingBlock.md)
- [new](new.md)
- [flush_block](flush_block.md)
- [base_prefix](base_prefix.md)
- [StyledChar](StyledChar.md)
- [RenderLine](RenderLine.md)
<!-- OMEN:SEE_ALSO:END -->
