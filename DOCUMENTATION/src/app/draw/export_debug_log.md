## export_debug_log

**Syntax:**
```rs
pub(super) fn export_debug_log(&mut self) -> Result<std::path::PathBuf, String>
```

**Description:**
Creates a timestamped debug log file in the application's logs directory and writes the current `debug_state.output` content to it. On success, it returns the absolute path to the created file; otherwise, it returns an error string describing the failure.

**Parameters:**
- None. The method operates on the instance (`self`) passed by reference.

**Returns:**
A `Result` containing:
- **Success**: The `PathBuf` pointing to the newly generated `.log` file (e.g., `.../omen_20231027_143059.log`).
- **Failure**: A `String` describing the error encountered during directory creation or file writing.

**Example:**
```rs
// Assuming `self` is an instance of the struct containing this method:
match self.export_debug_log() {
    Ok(log_path) => println!("Debug log exported to: {}", log_path.display()),
    Err(e)       => eprintln!("Failed to export debug log: {}", e),
}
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
