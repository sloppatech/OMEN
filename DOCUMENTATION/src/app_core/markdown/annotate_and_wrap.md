## annotate_and_wrap

**Syntax:**
```rs
pub fn annotate_and_wrap(text: &str, width: usize) -> Vec<(LineKind, String)>
```

**Description:**
Analyzes markdown text to classify each line into a specific `LineKind` (e.g., header, code block, list item) and splits prose lines that exceed the specified character `width`.

**Parameters:**
- `text` — The input markdown string to parse.
- `width` — The maximum character width for prose lines; lines longer than this are wrapped while preserving line kind context.

**Returns:**
A vector of tuples containing the detected `LineKind` and the resulting string segment (either original, fenced marker, or wrapped).

**Example:**
```rs
// Input: "## Header\nThis is a long sentence that exceeds width constraints."
// Output with width=10:
// [(Header, "## Header"), (Prose, "This is "), (Prose, "a long se"), (Prose, "ntence th"), ...]
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LineKind](LineKind.md)
- [render_markdown_with_selection](render_markdown_with_selection.md)
<!-- OMEN:SEE_ALSO:END -->
