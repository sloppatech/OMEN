## refresh_docs_ingest_picker

**Syntax:**
```rs
pub(crate) fn refresh_docs_ingest_picker(&mut self)
```

**Description:**
Reconstructs the directory list for the active docs ingest picker by scanning the current working directory. It updates the picker's entries with a sorted list of subdirectories, adds navigation options for the parent folder, and resets the cursor position if it exceeds the new entry count.

**Parameters:**
- None

**Returns:**
This function returns `()` (unit type).

**Example:**
```rs
// Usage within a struct that implements the picker logic
picker.refresh_docs_ingest_picker();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocsDirEntry](DocsDirEntry.md)
- [DocsIngestField](DocsIngestField.md)
- [DocsIngestPickerState](DocsIngestPickerState.md)
- [draw_docs_ingest_overlay](draw_docs_ingest_overlay.md)
- [open_docs_ingest_overlay](open_docs_ingest_overlay.md)
- [clamp_docs_ingest_picker_scroll](clamp_docs_ingest_picker_scroll.md)
- [handle_docs_ingest_input](handle_docs_ingest_input.md)
<!-- OMEN:SEE_ALSO:END -->
