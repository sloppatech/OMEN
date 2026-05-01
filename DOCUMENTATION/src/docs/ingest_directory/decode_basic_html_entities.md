## decode_basic_html_entities

**Syntax:**
```rs
fn decode_basic_html_entities(s: &str) -> String
```

**Description:**
Decodes common HTML entities found in titles by converting them to their corresponding characters. This minimal implementation avoids the dependency of an external HTML-entities crate.

**Parameters:**
- `s` — The input string slice containing potential HTML entities to decode.

**Returns:**
A new `String` with recognized entities replaced by their character equivalents (`&`, `<`, `>`, `"`, `'`).

**Example:**
```rs
let title = "Price &amp; Quality";
let decoded = decode_basic_html_entities(title);
// decoded == "Price & Quality"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [IngestScope](IngestScope.md)
- [from_str](from_str.md)
- [as_label](as_label.md)
- [IngestFormat](IngestFormat.md)
- [from_str](from_str_2.md)
- [DocsIngestProgressMsg](DocsIngestProgressMsg.md)
- [IngestDirectoryOptions](IngestDirectoryOptions.md)
- [IngestReport](IngestReport.md)
<!-- OMEN:SEE_ALSO:END -->
