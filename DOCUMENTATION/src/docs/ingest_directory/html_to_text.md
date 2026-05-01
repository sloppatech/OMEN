## html_to_text

**Syntax:**
```rs
fn html_to_text(html: &str) -> String;
```

**Description:**
Converts an HTML string into plain text, preferring a dedicated converter for accuracy and normalizing the result for chunking.

**Parameters:**
- `html` — The input HTML content as a string slice.

**Returns:**
A normalized `String` containing the extracted plain text.

**Example:**
```rs
let raw_html = "<p>Hello <b>World</b></p>";
let text: String = html_to_text(raw_html);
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
