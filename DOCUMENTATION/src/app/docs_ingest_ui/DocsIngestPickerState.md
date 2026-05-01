## DocsIngestPickerState

**Syntax:**
```rs
pub(crate) struct DocsIngestPickerState {
    pub(crate) cwd: PathBuf,
    pub(crate) entries: Vec<DocsDirEntry>,
    pub(crate) cursor: usize,
    pub(crate) scroll: u16,
    pub(crate) error: Option<String>,
}
```

**Description:**
Represents the mutable state for a document directory picker UI component. It tracks the current working directory, available entries, selection cursor position, scroll offset, and any active errors.

**Parameters:**
- `cwd` — The absolute path of the current working directory being browsed.
- `entries` — A vector containing the list of `DocsDirEntry` objects representing files or directories in the current location.
- `cursor` — The zero-based index of the currently selected item within the `entries` list.
- `scroll` — The vertical scroll offset (in lines) used to display the view.
- `error` — An optional error message string if a file system operation failed, or `None` if no errors are present.

**Returns:**
N/A (Struct definition only).

**Example:**
```rs
// Initialize state for an empty picker at current directory
let mut state = DocsIngestPickerState {
    cwd: std::env::current_dir().unwrap(),
    entries: Vec::new(),
    cursor: 0,
    scroll: 0,
    error: None,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocsDirEntry](DocsDirEntry.md)
- [DocsIngestField](DocsIngestField.md)
- [draw_docs_ingest_overlay](draw_docs_ingest_overlay.md)
- [open_docs_ingest_overlay](open_docs_ingest_overlay.md)
- [refresh_docs_ingest_picker](refresh_docs_ingest_picker.md)
- [clamp_docs_ingest_picker_scroll](clamp_docs_ingest_picker_scroll.md)
- [handle_docs_ingest_input](handle_docs_ingest_input.md)
<!-- OMEN:SEE_ALSO:END -->
