## markdown_or_text_to_text

**Syntax:**
```rs
fn markdown_or_text_to_text(s: &str) -> String
```

**Description:**
Converts the input string to a normalized text format, handling both Markdown and plain text inputs. This function serves as a wrapper around `normalize_text`.

**Parameters:**
- `s` — The input string containing either Markdown or plain text content.

**Returns:**
A `String` containing the normalized plain text version of the input.

**Example:**
```rs
let result = markdown_or_text_to_text("# Hello\nWorld");
// Result: "Hello World"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [normalize_text](normalize_text.md)
- [IngestScope](IngestScope.md)
- [from_str](from_str.md)
- [as_label](as_label.md)
- [IngestFormat](IngestFormat.md)
- [from_str](from_str_2.md)
- [DocsIngestProgressMsg](DocsIngestProgressMsg.md)
- [IngestDirectoryOptions](IngestDirectoryOptions.md)
<!-- OMEN:SEE_ALSO:END -->
