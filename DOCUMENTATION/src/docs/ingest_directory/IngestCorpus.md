## IngestCorpus

**Syntax:**
```rust
pub enum IngestCorpus {
    Default,
    ModuleSummaries,
}
```

**Description:**
Defines the available corpus options for selecting which source data to ingest into the directory.

**Parameters:**
- `Default` — Represents the standard ingestion set of files and metadata.
- `ModuleSummaries` — Represents a specialized set containing only high-level module summaries.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [IngestScope](IngestScope.md)
- [from_str](from_str.md)
- [as_label](as_label.md)
- [IngestFormat](IngestFormat.md)
- [from_str](from_str_2.md)
- [from_str](from_str_3.md)
- [default_krate](default_krate.md)
- [DocsIngestProgressMsg](DocsIngestProgressMsg.md)
<!-- OMEN:SEE_ALSO:END -->
