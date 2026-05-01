## DocsIngestProgressMsg

**Syntax:**
```rs
pub struct DocsIngestProgressMsg {
    pub files_done: usize,
    pub files_total: usize,
    pub current_file: String,
}
```

**Description:**
Represents progress information during document ingestion operations. Tracks the number of processed and total files along with the file currently being ingested.

**Fields:**
- `files_done` — Number of files successfully processed so far
- `files_total` — Total number of files to process in the operation
- `current_file` — Name or path of the file currently being ingested

**Example:**
```rs
let progress = DocsIngestProgressMsg {
    files_done: 10,
    files_total: 100,
    current_file: "document.pdf".to_string(),
};
println!("{}% complete", (progress.files_done as f64 / progress.files_total as f64) * 100.0);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [IngestScope](IngestScope.md)
- [from_str](from_str.md)
- [as_label](as_label.md)
- [IngestFormat](IngestFormat.md)
- [from_str](from_str_2.md)
- [IngestDirectoryOptions](IngestDirectoryOptions.md)
- [IngestReport](IngestReport.md)
- [default_should_ingest_ext](default_should_ingest_ext.md)
<!-- OMEN:SEE_ALSO:END -->
