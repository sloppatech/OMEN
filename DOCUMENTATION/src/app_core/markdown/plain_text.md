## plain_text

**Syntax:**
```rs
plain_text(&self) -> String
```

**Description:**
Converts the internal character representation into a standard plain text string, effectively stripping any markdown formatting.

**Parameters:**
- `self` — The instance containing the structured content.

**Returns:**
A `String` containing the unformatted, raw text content of the document structure.

**Example:**
```rs
let doc = MarkdownDocument::load("Hello *World*!");
let plain_text_output = doc.plain_text(); // Returns "Hello World!"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LineKind](LineKind.md)
- [StyledChar](StyledChar.md)
- [RenderLine](RenderLine.md)
- [RenderModel](RenderModel.md)
- [StyleSet](StyleSet.md)
- [ListState](ListState.md)
- [ItemState](ItemState.md)
- [FootnoteState](FootnoteState.md)
<!-- OMEN:SEE_ALSO:END -->
