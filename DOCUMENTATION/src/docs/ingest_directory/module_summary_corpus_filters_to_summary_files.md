## module_summary_corpus_filters_to_summary_files

**Syntax:**
```rs
fn module_summary_corpus_filters_to_summary_files()
```

**Description:**
This test function verifies that the `should_ingest_path` logic correctly filters paths based on an `IngestCorpus::ModuleSummaries` configuration. It ensures that documentation files under specific summary directories are ingested while unrelated files in the same scope are excluded.

**Parameters:**
None

**Example:**
```rs
// Minimal usage example of the test assertion logic
let opts = IngestDirectoryOptions {
    root: PathBuf::from("."),
    corpus: IngestCorpus::ModuleSummaries,
    ..Default::default() // other fields as appropriate for context
};

assert!(should_ingest_path(&opts, &Path::new("DOCUMENTATION/src/app/_module_summary.md")));
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [IngestScope](IngestScope.md)
- [IngestFormat](IngestFormat.md)
- [IngestCorpus](IngestCorpus.md)
- [IngestDirectoryOptions](IngestDirectoryOptions.md)
- [should_ingest_path](should_ingest_path.md)
- [from_str](from_str.md)
- [as_label](as_label.md)
- [from_str](from_str_2.md)
<!-- OMEN:SEE_ALSO:END -->
