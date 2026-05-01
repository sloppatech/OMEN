## handle_docs_ingest_input

**Syntax:**
```rs
pub(crate) async fn handle_docs_ingest_input(&mut self, key: KeyEvent);
```

**Description:**
Processes keyboard events to control the Docs Ingest UI state, including navigation within the directory picker and input field editing. It manages focus transitions between the root path/field inputs and the file selection dialog, handling special shortcuts for embedding and scope toggling.

**Parameters:**
- `key` — The `KeyEvent` instance containing the pressed key code and any associated modifiers (e.g., Control).

**Example:**
```rs
// Simulating a user pressing Ctrl+o to open the root directory picker
let mut event = KeyEvent::new(KeyCode::Char('o'), KeyModifiers::CONTROL);
ui.handle_docs_ingest_input(event);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocsIngestField](DocsIngestField.md)
- [DocsDirEntry](DocsDirEntry.md)
- [DocsIngestPickerState](DocsIngestPickerState.md)
- [refresh_docs_ingest_picker](refresh_docs_ingest_picker.md)
- [clamp_docs_ingest_picker_scroll](clamp_docs_ingest_picker_scroll.md)
- [draw_docs_ingest_overlay](draw_docs_ingest_overlay.md)
- [open_docs_ingest_overlay](open_docs_ingest_overlay.md)
<!-- OMEN:SEE_ALSO:END -->
