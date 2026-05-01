## record_file_read

**Syntax:**
```rs
pub fn record_file_read(&mut self, path: &str)
```

**Description:**
Records a file path to the internal list of files read since the last compaction, provided the path is valid and not already tracked.

**Parameters:**
- `path` — The string reference of the file path to be recorded.

**Example:**
```rs
// Minimal usage example
session.record_file_read("/var/log/app.log");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [record_file_modified](record_file_modified.md)
- [pressure_compact_history](pressure_compact_history.md)
- [estimated_context_fill_pct](estimated_context_fill_pct.md)
- [estimate_tokens](estimate_tokens.md)
- [estimate_message_tokens](estimate_message_tokens.md)
- [clamp_message_content](clamp_message_content.md)
- [strip_context_boundary](strip_context_boundary.md)
- [render_context_boundary_block](render_context_boundary_block.md)
<!-- OMEN:SEE_ALSO:END -->
