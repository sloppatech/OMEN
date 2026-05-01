## footnote_prefix

**Syntax:**
```rs
footnote_prefix(label: &str) -> String
```

**Description:**
Generates the required markdown prefix string used to define a footnote reference, given a specific label.

**Parameters:**
- `label` — The unique identifier or text label for the footnote.

**Returns:**
A formatted string that represents the start of a standard markdown footnote definition.

**Example:**
```rs
let prefix = footnote_prefix("Source"); // Returns "[Source]: "
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LineKind](LineKind.md)
- [StyledChar](StyledChar.md)
- [RenderLine](RenderLine.md)
- [plain_text](plain_text.md)
- [RenderModel](RenderModel.md)
- [StyleSet](StyleSet.md)
- [ListState](ListState.md)
- [ItemState](ItemState.md)
<!-- OMEN:SEE_ALSO:END -->
