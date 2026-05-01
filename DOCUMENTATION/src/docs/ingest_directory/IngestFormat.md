## IngestFormat

**Syntax:**
```rs
pub enum IngestFormat {
    Auto,
    Html,
    Markdown,
    Text,
}
```

**Description:**
Represents the supported file formats for ingest operations. It determines how source content is parsed and processed based on its structure or extension.

**Parameters:**
- None (Enumeration type)

**Example:**
```rs
// Example usage in a configuration context
let format = IngestFormat::Markdown;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [IngestScope](IngestScope.md)
- [from_str](from_str.md)
- [as_label](as_label.md)
- [from_str](from_str_2.md)
- [DocsIngestProgressMsg](DocsIngestProgressMsg.md)
- [IngestDirectoryOptions](IngestDirectoryOptions.md)
- [IngestReport](IngestReport.md)
- [default_should_ingest_ext](default_should_ingest_ext.md)
<!-- OMEN:SEE_ALSO:END -->
