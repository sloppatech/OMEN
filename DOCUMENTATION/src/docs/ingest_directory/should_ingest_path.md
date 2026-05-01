## should_ingest_path

**Syntax:**
```rs
fn should_ingest_path(opts: &IngestDirectoryOptions, path: &Path) -> bool
```

**Description:**
Determines whether a specific file path should be included in the ingestion process based on the configured corpus and format options. It delegates to `default_should_ingest_ext` for default corpora with auto-format detection or checks if the path matches module summary criteria otherwise.

**Parameters:**
- `opts` — The current `IngestDirectoryOptions` containing configuration details such as the selected corpus and file format.
- `path` — A reference to a `Path` representing the file system location being evaluated for ingestion.

**Returns:**
`true` if the path meets the criteria defined by the active corpus and options; otherwise, `false`.

**Example:**
```rs
// Returns true if 'src/main.rs' is processed under default settings with auto format detection
let opts = IngestDirectoryOptions { 
    corpus: IngestCorpus::Default, 
    format: IngestFormat::Auto 
};
should_ingest_path(&opts, &Path::new("src/main.rs"));
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [IngestFormat](IngestFormat.md)
- [IngestCorpus](IngestCorpus.md)
- [IngestDirectoryOptions](IngestDirectoryOptions.md)
- [default_should_ingest_ext](default_should_ingest_ext.md)
- [is_module_summary_path](is_module_summary_path.md)
- [IngestScope](IngestScope.md)
- [from_str](from_str.md)
- [as_label](as_label.md)
<!-- OMEN:SEE_ALSO:END -->
