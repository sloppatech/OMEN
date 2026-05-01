## export_session_to_markdown

**Syntax:**
```rs
pub(super) fn export_session_to_markdown(&mut self) -> Result<std::path::PathBuf, String>
```

**Description:**
Exports the current application session state and chat history to a timestamped Markdown file within the logs directory. It handles directory creation and returns the path to the generated file or an error message if the operation fails.

**Parameters:**
- None (method operates on `self` instance).

**Returns:**
A `Result` containing the absolute path (`std::path::PathBuf`) of the created Markdown file, or a `String` describing the error that occurred during directory creation or file writing.

**Example:**
```rs
// Assuming 'app' is an instance with session data populated:
let export_path = app.export_session_to_markdown()?;
println!("Session exported to: {}", export_path.display());
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LineKind](LineKind.md)
- [draw](draw.md)
- [draw_main_content](draw_main_content.md)
- [draw_center_content](draw_center_content.md)
- [draw_right_content](draw_right_content.md)
- [draw_overlays](draw_overlays.md)
- [draw_tool_prompt](draw_tool_prompt.md)
- [draw_unload_prompt](draw_unload_prompt.md)
<!-- OMEN:SEE_ALSO:END -->
