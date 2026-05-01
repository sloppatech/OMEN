## default_should_ingest_ext

**Syntax:**
```rs
fn default_should_ingest_ext(ext: Option<&std::ffi::OsStr>) -> bool
```

**Description:**
Determines whether a file extension is recognized as valid for ingestion by checking against a standard set of text-based formats. It safely handles invalid or non-UTF-8 strings by returning false.

**Parameters:**
- `ext` — The file extension to check, which may be `None` or an OS string that might not convert to valid UTF-8.

**Returns:**
`true` if the extension is one of `.html`, `.htm`, `.md`, `.markdown`, or `.txt` (case-insensitive); otherwise `false`.

**Example:**
```rs
// Checks if a file with extension "HTML" should be ingested
assert_eq!(default_should_ingest_ext(Some(std::ffi::OsStr::new("HTML"))), true);

// Returns false for non-UTF8 extensions or unsupported formats
assert_eq!(default_should_ingest_ext(Some(std::ffi::OsStr::new("exe"))), false);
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
