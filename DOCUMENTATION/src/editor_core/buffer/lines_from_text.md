## lines_from_text

**Syntax:**
```rs
fn lines_from_text(text: &str) -> Vec<String>
```

**Description:**
Converts a string into a vector of strings, splitting by the newline character. Ensures that an empty input returns a vector containing one empty string to represent a single line.

**Parameters:**
- `text` — The input text string to be split into lines.

**Returns:**
A vector of strings where each element is a line from the original text. If the input is empty, the vector contains exactly one empty string.

**Example:**
```rs
// Input: "Hello\nWorld"
// Output: ["Hello", "World"]

// Input: ""
// Output: [""]
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [from_text](from_text.md)
- [to_text](to_text.md)
- [perform_action](perform_action.md)
- [selected_text](selected_text.md)
- [cursor_position](cursor_position.md)
- [line_len](line_len.md)
- [selection_range](selection_range.md)
- [visible_lines](visible_lines.md)
<!-- OMEN:SEE_ALSO:END -->
