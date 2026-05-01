## render_numbered_snippet

**Syntax:**
```rs
fn render_numbered_snippet(lines: &[&str], start: usize, end: usize, prefix: &str) -> String
```

**Description:**
Formats a specified range of string lines into a numbered snippet with a customizable prefix.

**Parameters:**
- `lines` — The array slice containing the raw strings to be rendered.
- `start` — The zero-based index where numbering should begin (inclusive).
- `end` — The zero-based index where numbering should end (exclusive).
- `prefix` — A custom string prefix added before the line number.

**Returns:**
A `String` containing the formatted, numbered snippet lines.

**Example:**
```rs
let content = ["Line 1", "Line 2", "Line 3"];
render_numbered_snippet(&content, 0, 3, "---");
// Output:
// ---    1 | Line 1
// ---    2 | Line 2
// ---    3 | Line 3
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [FileReadTool](FileReadTool.md)
- [generate_file_hybrid](generate_file_hybrid.md)
- [generate_file_delta](generate_file_delta.md)
- [finalize_file_view_result](finalize_file_view_result.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
