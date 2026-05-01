## extract_line_range

**Syntax:**
```rs
fn extract_line_range(source: &str, start_line: usize, end_line: usize) -> String;
```

**Description:**
Extracts a contiguous range of lines from the source string, ensuring the indices are within valid bounds. It normalizes the `start_line` and `end_line` values to ensure they are at least 1 and that the start index does not exceed the end index.

**Parameters:**
- `source` — The input string containing the full text to extract from.
- `start_line` — The 1-based starting line number of the range (inclusive).
- `end_line` — The 1-based ending line number of the range (inclusive).

**Returns:**
The substring consisting of lines from `start_line` to `end_line`, joined by newline characters. Returns an empty string if the source is empty or if the calculated indices result in no valid lines.

**Example:**
```rs
let content = "Line 1\nLine 2\nLine 3";
let range = extract_line_range(content, 2, 3);
// Result: "Line 2\nLine 3"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [AstNitSerializeTool](AstNitSerializeTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
