## IngestReport

**Syntax:**
```rs
pub struct IngestReport {
    pub files_seen: usize,
    pub files_ingested: usize,
    pub docs_items_upserted: usize,
    pub embed_requested: bool,
    pub embed_enabled: bool,
    pub embed_skipped_reason: Option<String>,
    pub qdrant_healthy: Option<bool>,
    pub embedded_chunks_succeeded: usize,
    pub embedded_chunks_failed: usize,
    pub embedded_chunks_skipped_short: usize,
    pub embedded_chunks_attempted: usize,
    pub first_embed_error: Option<String>,
    pub skipped_too_large: usize,
}
```

**Description:**
A struct representing the summary statistics of a document ingestion process, including file counts and embedding metrics. It tracks both successful operations and failure reasons to provide visibility into the health of the ingest pipeline.

**Parameters:**
- `files_seen` — Total number of files encountered during the scan.
- `files_ingested` — Number of files successfully processed for ingestion.
- `docs_items_upserted` — Count of document items inserted or updated in the database.
- `embed_requested` — Flag indicating if embedding was requested by the user.
- `embed_enabled` — Flag indicating if embedding features are currently enabled in the system.
- `embed_skipped_reason` — Optional error message explaining why embeddings were skipped (if applicable).
- `qdrant_healthy` — Optional status indicator showing if the Qdrant vector database is healthy.
- `embedded_chunks_succeeded` — Number of text chunks successfully embedded and stored.
- `embedded_chunks_failed` — Number of embedding attempts that resulted in errors.
- `embedded_chunks_skipped_short` — Count of chunks skipped due to being below minimum length thresholds.
- `embedded_chunks_attempted` — Total number of chunks submitted for embedding processing.
- `first_embed_error` — Optional message containing the error details from the first encountered embedding failure.
- `skipped_too_large` — Number of chunks skipped because they exceeded maximum size limits.

**Example:**
```rs
// Usage example in Rust (Delphi 5 does not support Rust syntax directly, this is for context)
let report = IngestReport {
    files_seen: 100,
    files_ingested: 95,
    docs_items_upserted: 420,
    embed_requested: true,
    embed_enabled: true,
    embed_skipped_reason: None,
    qdrant_healthy: Some(true),
    embedded_chunks_succeeded: 380,
    embedded_chunks_failed: 10,
    embedded_chunks_skipped_short: 5,
    embedded_chunks_attempted: 400,
    first_embed_error: None,
    skipped_too_large: 5,
};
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
- [default_should_ingest_ext](default_should_ingest_ext.md)
<!-- OMEN:SEE_ALSO:END -->
