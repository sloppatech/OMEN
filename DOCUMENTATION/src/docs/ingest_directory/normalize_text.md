## normalize_text

**Syntax:**
```rs
fn normalize_text(mut s: String) -> String
```

**Description:**
Normalizes Windows-style line endings (`\r\n`) to Unix style (`\n`) and removes trailing spaces from each line. This ensures stable text chunking by standardizing formatting.

**Parameters:**
- `s` — The input string to be normalized.

**Returns:**
The processed string with uniform newlines and trimmed lines, returned as a new `String`.

**Example:**
```rs
// Input: "Hello  \r\nWorld\r\n"
let result = normalize_text("Hello  \r\nWorld\r\n".to_string());
// Output: "Hello\nWorld"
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
