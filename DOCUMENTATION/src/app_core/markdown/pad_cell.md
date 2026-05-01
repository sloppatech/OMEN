## pad_cell

**Syntax:**
```rs
fn pad_cell(text: &str, width: usize, alignment: Alignment) -> String
```

**Description:**
Pads a given string to reach a specified width using spaces, aligning the content based on the provided enumeration value. If the input text already meets or exceeds the target width, the original text is returned unmodified.

**Parameters:**
- `text` — The string content that needs padding.
- `width` — The required total character width of the resulting padded cell.
- `alignment` — Determines how the padding spaces are distributed (e.g., Right, Center, Left).

**Returns:**
A new `String` containing the original text padded to exactly the specified `width`.

**Example:**
```rs
// Pads "Hello" to width 10, aligning it right
let result = pad_cell("Hello", 10, Alignment::Right); // Result: "-----Hello" (where - is space)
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
