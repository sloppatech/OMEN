## draw_docs_root_picker_overlay

**Syntax:**
```rs
pub fn draw_docs_root_picker_overlay(
    frame: &mut Frame,
    area: Rect,
    cwd: &str,
    options: &[String],
    cursor: usize,
    scroll: u16,
    error: Option<&str>,
    theme: &crate::ui::theme::Theme,
)
```

**Description:**
Renders a centered overlay window for selecting or confirming a documentation root directory. It displays the current path, any active errors, and a scrollable list of available directories with styling applied from the provided theme.

**Parameters:**
- `frame` — The rendering context used to draw widgets and update the buffer.
- `area` — The boundary rectangle within which the overlay is centered (the overlay occupies 2/3 of this area).
- `cwd` — The string representing the current working directory path to display in the header.
- `options` — A slice of strings containing the list of available directories to render in the selection list.
- `cursor` — The zero-based index of the currently selected item within the visible portion of the list.
- `scroll` — The number of rows by which the list is scrolled down from the top.
- `error` — An optional error message string; if present, it is displayed in red below the header information.
- `theme` — A reference to the active theme used for styling borders, text colors, and background colors.

**Example:**
```rs
// Minimal usage example within a TUI application loop
draw_docs_root_picker_overlay(
    &mut frame,
    screen_area,
    "/home/user/docs",
    &["/var/docs", "/opt/manuals"],
    0, // cursor
    0, // scroll
    Some("Permission denied"),
    &app.theme
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [draw_docs_ingest_overlay](draw_docs_ingest_overlay.md)
<!-- OMEN:SEE_ALSO:END -->
