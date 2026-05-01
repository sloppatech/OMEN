## from_str

**Syntax:**
```rs
pub fn from_str(s: &str) -> Self
```

**Description:**
Parses a string slice to determine the document format based on its file extension. It performs a case-insensitive comparison against known extensions like "html", "markdown", and "text".

**Parameters:**
- `s` — The input string containing the file extension or name to parse.

**Returns:**
An instance of the enum representing the detected format: `Html`, `Markdown`, `Text`, or `Auto`.

**Example:**
```rs
let fmt = DocumentFormat::from_str("README.MD");
// Result: DocumentFormat::Markdown
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [from_str](from_str.md)
- [IngestScope](IngestScope.md)
- [as_label](as_label.md)
- [IngestFormat](IngestFormat.md)
- [DocsIngestProgressMsg](DocsIngestProgressMsg.md)
- [IngestDirectoryOptions](IngestDirectoryOptions.md)
- [IngestReport](IngestReport.md)
- [default_should_ingest_ext](default_should_ingest_ext.md)
<!-- OMEN:SEE_ALSO:END -->
