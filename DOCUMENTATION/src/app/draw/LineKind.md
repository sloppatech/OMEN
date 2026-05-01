## LineKind

**Syntax:**
```rust
pub enum LineKind {
    Prose,
    CodeFence,
    CodeFenceMarker(String),
    Header,
    ListItem,
}
```

**Description:**
Represents the various types of lines encountered during markdown parsing. It distinguishes between standard text, code blocks, markers for fenced code, headers, and list items.

**Parameters:**
- `CodeFenceMarker` — A string containing the delimiter (e.g., "```") used to mark a code fence boundary.

**Example:**
```rust
// Matching against line types in parser logic
match line.kind {
    LineKind::Header => process_header(line),
    LineKind::CodeFenceMarker(delim) => start_fenced_code(&delim),
    _ => consume_text(line),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [draw](draw.md)
- [draw_main_content](draw_main_content.md)
- [draw_center_content](draw_center_content.md)
- [draw_right_content](draw_right_content.md)
- [draw_overlays](draw_overlays.md)
- [draw_tool_prompt](draw_tool_prompt.md)
- [draw_unload_prompt](draw_unload_prompt.md)
- [draw_startup_prompt](draw_startup_prompt.md)
<!-- OMEN:SEE_ALSO:END -->
