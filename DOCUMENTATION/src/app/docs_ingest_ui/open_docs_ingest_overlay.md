## open_docs_ingest_overlay

**Syntax:**
```rs
pub(crate) fn open_docs_ingest_overlay(&mut self)
```

**Description:**
Opens the documentation ingestion overlay by determining a default root directory based on the currently selected tree node and initializing the ingest state to ready. It explicitly sets the UI focus to `DocsIngest` to ensure immediate visual feedback before the asynchronous update cycle completes.

**Parameters:**
- None

**Returns:**
None (Void function)

**Example:**
```rs
// Usage within a button click handler or key binding:
my_ui.open_docs_ingest_overlay();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocsIngestField](DocsIngestField.md)
- [DocsDirEntry](DocsDirEntry.md)
- [DocsIngestPickerState](DocsIngestPickerState.md)
- [draw_docs_ingest_overlay](draw_docs_ingest_overlay.md)
- [refresh_docs_ingest_picker](refresh_docs_ingest_picker.md)
- [clamp_docs_ingest_picker_scroll](clamp_docs_ingest_picker_scroll.md)
- [handle_docs_ingest_input](handle_docs_ingest_input.md)
<!-- OMEN:SEE_ALSO:END -->
