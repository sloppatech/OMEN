## wrap_table_cell

**Syntax:**
```rs
fn wrap_table_cell(text: &str, width: usize) -> Vec<String>
```

**Description:**
Wraps a given string of text into multiple lines, ensuring that no resulting line exceeds the specified character `width`. This is useful for formatting content within constrained table cells.

**Parameters:**
- `text` — The input string content to be wrapped.
- `width` — The maximum allowed column width (in characters) for any resulting line.

**Returns:**
A vector of strings (`Vec<String>`), where each string represents a wrapped line of text that adheres to the specified width constraint. If the input is empty, it returns a vector containing one empty string.

**Example:**
```rs
let text = "This is a sample sentence.";
let width = 10;
let lines = wrap_table_cell(text, width);
// lines will contain ["This is ", "a sample", "sentence."].
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [chunk_text_to_width](chunk_text_to_width.md)
- [LineKind](LineKind.md)
- [StyledChar](StyledChar.md)
- [RenderLine](RenderLine.md)
- [plain_text](plain_text.md)
- [RenderModel](RenderModel.md)
- [StyleSet](StyleSet.md)
<!-- OMEN:SEE_ALSO:END -->
