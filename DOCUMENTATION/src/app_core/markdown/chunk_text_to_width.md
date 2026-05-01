## chunk_text_to_width

**Syntax:**
```rs
fn chunk_text_to_width(text: &str, width: usize) -> Vec<String>
```

**Description:**
Splits a given string into a vector of substrings, ensuring that no resulting chunk exceeds the specified character width. This function correctly handles variable-width Unicode characters when calculating segment boundaries.

**Parameters:**
- `text` — The input string content to be segmented.
- `width` — The maximum allowed visual width for any single chunk (must be at least 1).

**Returns:**
A vector of strings (`Vec<String>`), where each element is a substring segment that respects the given width constraint. If the input text was empty, it returns a vector containing one empty string.

**Example:**
```rs
let text = "Hello World!";
let chunks = chunk_text_to_width(text, 10);
// chunks will contain ["Hello Worl", "d!"] (assuming standard character widths)
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [LineKind](LineKind.md)
- [StyledChar](StyledChar.md)
- [RenderLine](RenderLine.md)
- [plain_text](plain_text.md)
- [RenderModel](RenderModel.md)
- [StyleSet](StyleSet.md)
- [ListState](ListState.md)
<!-- OMEN:SEE_ALSO:END -->
