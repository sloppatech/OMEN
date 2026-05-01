## clamp_docs_ingest_picker_scroll

**Syntax:**
```rs
pub(crate) fn clamp_docs_ingest_picker_scroll(&mut self, page_size: usize)
```

**Description:**
Clamps the scroll position of the document ingest picker to ensure the current cursor remains visible within the allocated view window. If no picker is initialized or `page_size` is zero, the function returns immediately without modifying state.

**Parameters:**
- `page_size` — The number of items currently visible in the picker's viewport; automatically treated as at least 1.

**Returns:**
None (void).

**Example:**
```rs
// Ensure cursor stays within view when page size is small
picker.clamp_docs_ingest_picker_scroll(5); 
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocsIngestField](DocsIngestField.md)
- [DocsDirEntry](DocsDirEntry.md)
- [DocsIngestPickerState](DocsIngestPickerState.md)
- [draw_docs_ingest_overlay](draw_docs_ingest_overlay.md)
- [open_docs_ingest_overlay](open_docs_ingest_overlay.md)
- [refresh_docs_ingest_picker](refresh_docs_ingest_picker.md)
- [handle_docs_ingest_input](handle_docs_ingest_input.md)
<!-- OMEN:SEE_ALSO:END -->
