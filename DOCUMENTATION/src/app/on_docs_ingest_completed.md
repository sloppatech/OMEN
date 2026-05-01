## on_docs_ingest_completed

**Syntax:**
```rs
pub fn on_docs_ingest_completed(&mut self, result: &str)
```

**Description:**
Called when document ingestion completes. Updates the application state to mark ingestion as finished and stores the completion status for UI updates.

**Parameters:**
- `result` — The completion message/result string from the ingestion process

**Example:**
```rs
// Called after a background ingest task finishes
app.on_docs_ingest_completed("Documents processed successfully");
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
