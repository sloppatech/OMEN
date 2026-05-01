## IngestScope

**Syntax:**
```rs
pub enum IngestScope {
    Global,
    Project,
}
```

**Description:**
Defines the scope level for data ingestion operations. Determines whether ingest actions apply globally across all projects or only to a specific project context.

**Example:**
```rs
// Specify which project to ingest from
let scope = IngestScope::Project;

// Apply ingest rules system-wide
let global_scope = IngestScope::Global;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [from_str](from_str.md)
- [as_label](as_label.md)
- [IngestFormat](IngestFormat.md)
- [from_str](from_str_2.md)
- [DocsIngestProgressMsg](DocsIngestProgressMsg.md)
- [IngestDirectoryOptions](IngestDirectoryOptions.md)
- [IngestReport](IngestReport.md)
- [default_should_ingest_ext](default_should_ingest_ext.md)
<!-- OMEN:SEE_ALSO:END -->
