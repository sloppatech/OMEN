## render

**Syntax:**
```rs
fn render(self, content: &str) -> RenderModel
```

**Description:**
Parses a given markdown string (`content`) using advanced options and converts it into a structured `RenderModel`. This method processes various formatting elements like tables, footnotes, and task lists.

**Parameters:**
- `content` — The raw markdown content string to be parsed and rendered.

**Returns:**
A `RenderModel` containing the processed lines of formatted content.

**Example:**
```rs
let model = my_renderer.render("## Heading\nContent here.");
// model now holds the structured representation of the markdown
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [RenderModel](RenderModel.md)
- [handle_event](handle_event.md)
- [flush_block](flush_block.md)
- [byte_to_char_idx](byte_to_char_idx.md)
- [LineKind](LineKind.md)
- [StyledChar](StyledChar.md)
- [RenderLine](RenderLine.md)
- [plain_text](plain_text.md)
<!-- OMEN:SEE_ALSO:END -->
