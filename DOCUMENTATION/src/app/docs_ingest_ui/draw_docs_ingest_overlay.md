## draw_docs_ingest_overlay

**Syntax:**
```rs
pub(crate) fn draw_docs_ingest_overlay(&self, area: Rect, frame: &mut Frame);
```

**Description:**
Renders the documentation ingestion status overlay and, if active, a file picker overlay for selecting root directories. It updates the UI to reflect ingestion progress, configuration states (such as vector database embedding), and user interaction within the specified rectangular area.

**Parameters:**
- `area` — The `Rect` defining the screen region where the overlays should be drawn.
- `frame` — A mutable reference to the current TUI frame used for rendering components.

**Example:**
```rs
// Called internally by the UI loop to update the docs ingest view
fn draw_ui(&mut self, area: Rect, frame: &mut Frame) {
    self.draw_docs_ingest_overlay(area, frame);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocsIngestField](DocsIngestField.md)
- [DocsDirEntry](DocsDirEntry.md)
- [DocsIngestPickerState](DocsIngestPickerState.md)
- [open_docs_ingest_overlay](open_docs_ingest_overlay.md)
- [refresh_docs_ingest_picker](refresh_docs_ingest_picker.md)
- [clamp_docs_ingest_picker_scroll](clamp_docs_ingest_picker_scroll.md)
- [handle_docs_ingest_input](handle_docs_ingest_input.md)
<!-- OMEN:SEE_ALSO:END -->
