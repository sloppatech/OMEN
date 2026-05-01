## on_docs_ingest_progress

**Syntax:**
```rs
pub fn on_docs_ingest_progress(&mut self, files_done: usize, files_total: usize, current_file: &str)
```

**Description:**
Updates the internal state with the current progress of document ingestion and triggers a UI redraw. It records the number of completed files, total files expected, and the name of the file currently being processed.

**Parameters:**
- `files_done` — The count of files that have been successfully ingested so far.
- `files_total` — The total number of files scheduled for ingestion.
- `current_file` — The filename or path of the document currently being processed.

**Returns:**
None (void).

**Example:**
```rs
// Example usage within a progress tracking loop
let mut app = MyApp::new();
app.on_docs_ingest_progress(5, 100, "report_v2.pdf");
// This sets the state to "Processed: 5/100 (report_v2.pdf)" and flags for redraw.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ModelSelectionDecision](ModelSelectionDecision.md)
- [decide_model_selection](decide_model_selection.md)
- [SnippetManifest](SnippetManifest.md)
- [Snippet](Snippet.md)
- [App](App.md)
- [save_config](save_config.md)
- [load_snippets](load_snippets.md)
- [new](new.md)
<!-- OMEN:SEE_ALSO:END -->
