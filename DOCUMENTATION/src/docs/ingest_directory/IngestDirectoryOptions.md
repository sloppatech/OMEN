## IngestDirectoryOptions

**Syntax:**
```rs
pub struct IngestDirectoryOptions {
    pub root: PathBuf,
    pub scope: IngestScope,
    pub krate: String,
    pub format: IngestFormat,
    pub embed: bool,
    pub max_files: Option<usize>,
    pub max_bytes_per_file: usize,
    pub progress_tx: Option<tokio::sync::mpsc::UnboundedSender<DocsIngestProgressMsg>>,
}
```

**Description:**
Configuration structure for controlling how a directory is ingested into documentation. It defines the target root, scope, crate name, output format, and various constraints like file limits and byte size caps.

**Parameters:**
- `root` — The absolute path to the directory to be processed.
- `scope` — Defines the filtering criteria for which files or modules are included in the ingest.
- `krate` — The name of the crate associated with this documentation generation task.
- `format` — Specifies the output format (e.g., JSON, HTML) for the generated documentation.
- `embed` — If true, embeds assets directly into the output rather than referencing external files.
- `max_files` — Optional limit on the maximum number of files to ingest; if None, no file count limit is applied.
- `max_bytes_per_file` — The hard upper bound for the size (in bytes) allowed per individual file during ingestion.
- `progress_tx` — An optional channel sender used to emit progress messages (`DocsIngestProgressMsg`) during the processing of files.

**Example:**
```rs
let options = IngestDirectoryOptions {
    root: PathBuf::from("/path/to/docs"),
    scope: IngestScope::All,
    krate: String::from("my_krate"),
    format: IngestFormat::Html,
    embed: true,
    max_files: Some(100),
    max_bytes_per_file: 1024 * 1024, // 1MB
    progress_tx: None,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [IngestScope](IngestScope.md)
- [IngestFormat](IngestFormat.md)
- [DocsIngestProgressMsg](DocsIngestProgressMsg.md)
- [from_str](from_str.md)
- [as_label](as_label.md)
- [from_str](from_str_2.md)
- [IngestReport](IngestReport.md)
- [default_should_ingest_ext](default_should_ingest_ext.md)
<!-- OMEN:SEE_ALSO:END -->
