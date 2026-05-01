## draw_docs_ingest_overlay

**Syntax:**
```rs
pub fn draw_docs_ingest_overlay(
    frame: &mut Frame,
    area: Rect,
    root: &str,
    krate: &str,
    scope: &str,
    embed: bool,
    embed_enabled: bool,
    qdrant_healthy: Option<bool>,
    status: Option<&str>,
    active_field: &str,
    running: bool,
    files_done: usize,
    files_total: usize,
    current_file: &str,
    frame_count: u64,
    theme: &crate::ui::theme::Theme,
)
```

**Description:**
Renders a centered overlay window displaying the status of document ingestion (scanning or processing). It dynamically adjusts its content to show progress bars and spinning indicators when active, or configuration details and key bindings when idle.

**Parameters:**
- `frame` — The rendering frame context used to draw widgets.
- `area` — The available screen area from which the overlay calculates its position and size.
- `root` — The root directory path currently selected in the UI.
- `krate` — The name of the target crate being indexed.
- `scope` — The specific scope or module path for indexing.
- `embed` — Boolean indicating if the documentation is set to be embedded.
- `embed_enabled` — Boolean indicating if embedding functionality is currently enabled.
- `qdrant_healthy` — Optional boolean indicating the health status of the Qdrant vector database connection (Some(true)=OK, Some(false)=ERR, None=Unknown).
- `status` — Optional string providing a final status message or error text when not running.
- `active_field` — Identifies which input field is currently focused ("root" or "crate") to determine cursor placement and styling.
- `running` – Boolean flag indicating if the ingestion process is currently active.
- `files_done` – Count of files processed so far during the current session.
- `files_total` – Total number of files detected for processing.
- `current_file` – The filename currently being processed, shown when running.
- `frame_count` – A counter used to cycle through spinner characters for visual feedback.
- `theme` – The UI theme object providing colors and styles for the overlay components.

**Example:**
```rs
// Usage within a TUI render loop
fn draw(f: &mut Frame, app: &App) {
    let area = f.area(); // Full screen or specific widget area
    draw_docs_ingest_overlay(
        f,
        area,
        "/docs/root",
        "my_crate",
        "core::utils",
        true,
        true,
        Some(true),
        None,
        "root",
        false, // Not running yet
        0, 0,
        "",
        0,
        &app.theme,
    );
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [draw_docs_root_picker_overlay](draw_docs_root_picker_overlay.md)
<!-- OMEN:SEE_ALSO:END -->
