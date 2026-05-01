## ingest_directory

**Syntax:**
```rs
pub async fn ingest_directory(config: &Config, opts: IngestDirectoryOptions) -> Result<IngestReport>
```

**Description:**
Asynchronously ingests documentation files from a specified directory or file, processes them into chunks, and upserts them into the configured storage backend. It optionally embeds these chunks into a vector database if enabled by configuration and available.

**Parameters:**
- `config` — The global application configuration containing settings for storage, embedding, LLM clients, and chunking limits.
- `opts` — Options controlling the ingestion behavior, including the target path (crate label), scope (project vs global), format detection rules, file size limits, and progress reporting channels.

**Returns:**
A `Result<IngestReport>` containing a summary of the operation, including counts for files seen/ingested, items upserted, embedding statistics (succeeded/failed/skipped), and any error reasons if embedding was disabled or failed health checks.

**Example:**
```rs
let opts = IngestDirectoryOptions {
    krate: "my-crate".to_string(),
    root: PathBuf::from("./docs"),
    scope: IngestScope::Project,
    embed: true,
    ..Default::default()
};

match ingest_directory(&config, opts).await {
    Ok(report) => println!("Ingested {} files, upserted {} items.", report.files_ingested, report.docs_items_upserted),
    Err(e) => eprintln!("Ingestion failed: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [IngestScope](IngestScope.md)
- [as_label](as_label.md)
- [IngestFormat](IngestFormat.md)
- [DocsIngestProgressMsg](DocsIngestProgressMsg.md)
- [IngestDirectoryOptions](IngestDirectoryOptions.md)
- [IngestReport](IngestReport.md)
- [default_should_ingest_ext](default_should_ingest_ext.md)
- [select_format](select_format.md)
<!-- OMEN:SEE_ALSO:END -->
