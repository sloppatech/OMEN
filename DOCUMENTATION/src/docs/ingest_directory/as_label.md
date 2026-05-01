## as_label

**Syntax:**
```rs
pub fn as_label(&self) -> &'static str
```

**Description:**
Returns a static string identifier corresponding to the current enum variant.

**Returns:**
A literal string value: "global" if the instance is Global, or "project" if Project.

**Example:**
```rs
let label = my_variant.as_label();
// Returns "global" for Variant::Global
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [IngestScope](IngestScope.md)
- [from_str](from_str.md)
- [IngestFormat](IngestFormat.md)
- [from_str](from_str_2.md)
- [DocsIngestProgressMsg](DocsIngestProgressMsg.md)
- [IngestDirectoryOptions](IngestDirectoryOptions.md)
- [IngestReport](IngestReport.md)
- [default_should_ingest_ext](default_should_ingest_ext.md)
<!-- OMEN:SEE_ALSO:END -->
