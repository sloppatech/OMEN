## push\_rule

**Syntax:**
```rs
fn push_rule(&mut self, source_idx: usize)
```

**Description:**
Adds a horizontal rule (a separator line) of the current width to the document's content stream. This function ensures the rule is correctly attributed to the specified source index.

**Parameters:**
- `source_idx` — The index within the source file that should be associated with this structural element.

**Example:**
```rs
// Assuming 'self' refers to a markdown builder context
builder.push_rule(current_line_index);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LineKind](LineKind.md)
- [StyledChar](StyledChar.md)
- [RenderLine](RenderLine.md)
- [flush_block](flush_block.md)
- [plain_text](plain_text.md)
- [RenderModel](RenderModel.md)
- [StyleSet](StyleSet.md)
- [ListState](ListState.md)
<!-- OMEN:SEE_ALSO:END -->
