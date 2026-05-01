## from_str

**Syntax:**
```rs
pub fn from_str(s: &str) -> Self
```

**Description:**
Parses a string to determine the scope of an operation. It matches the lowercase input against "project"; any other value defaults to global.

**Parameters:**
- `s` — The string slice to parse.

**Returns:**
`Self::Project` if the string equals "project" (case-insensitive); otherwise, returns `Self::Global`.

**Example:**
```rs
// Returns ProjectScope::Project
let scope = Scope::from_str("PROJECT"); 

// Returns Scope::Global
let scope = Scope::from_str("environment"); 
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [from_str](from_str_2.md)
- [IngestScope](IngestScope.md)
- [as_label](as_label.md)
- [IngestFormat](IngestFormat.md)
- [DocsIngestProgressMsg](DocsIngestProgressMsg.md)
- [IngestDirectoryOptions](IngestDirectoryOptions.md)
- [IngestReport](IngestReport.md)
- [default_should_ingest_ext](default_should_ingest_ext.md)
<!-- OMEN:SEE_ALSO:END -->
