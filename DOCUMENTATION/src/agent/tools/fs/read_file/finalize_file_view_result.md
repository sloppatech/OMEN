## finalize_file_view_result

**Syntax:**
```rs
finalize_file_view_result(
    tracker: &mut ReadTracker,
    path_str: &str,
    rendered: String,
    raw_content: &str,
    session_id: Option<&str>,
) -> Result<String>
```

**Description:**
Processes the final view result of reading a file, checking against read limits and applying sanitization or warning messages based on the current state.

**Parameters:**
- `tracker` — Mutable reference to the tracking object used to check historical reads for the given path.
- `path_str` — The absolute string path of the file that was viewed.
- `rendered` — The content of the file after necessary rendering and formatting has occurred.
- `raw_content` — The raw, unformatted content of the file.
- `session_id` — Optional ID identifying the current user session for logging purposes.

**Returns:**
A `Result<String>` containing either the sanitized view result string or a formatted message indicating caching status or read blocking warnings.

**Example:**
```rs
// Use this function after reading raw content to get the final displayable output.
let result = finalize_file_view_result(tracker, "path/to/file", rendered_content, raw_data, Some("session123"));
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [FileReadTool](FileReadTool.md)
- [render_numbered_snippet](render_numbered_snippet.md)
- [generate_file_hybrid](generate_file_hybrid.md)
- [generate_file_delta](generate_file_delta.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
