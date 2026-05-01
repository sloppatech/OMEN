## on_docs_ingest_failed

**Syntax:**
```rs
pub fn on_docs_ingest_failed(&mut self, error: &str)
```

**Description:**
Handles the failure of a documentation ingestion process by updating internal state flags and setting an error message. It stops the running flag, records the specific error details, and triggers a UI redraw to reflect the new status.

**Parameters:**
- `error` — A string slice describing the cause of the ingestion failure.

**Example:**
```rs
// Minimal usage example within a state machine or event loop
if let Some(err) = ingest_result.err() {
    self.on_docs_ingest_failed(&err);
}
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
