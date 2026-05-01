## record_file_modified

**Syntax:**
```rs
pub fn record_file_modified(&mut self, path: &str) { ... }
```

**Description:**
Records a file path if it has been modified since the last compaction. The method ensures that empty paths are ignored and prevents duplicate entries in the tracking list.

**Parameters:**
- `path` — The string reference representing the file path to track.

**Example:**
```rs
session.record_file_modified("docs/report.txt");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [record_file_read](record_file_read.md)
- [pressure_compact_history](pressure_compact_history.md)
- [estimated_context_fill_pct](estimated_context_fill_pct.md)
- [estimate_tokens](estimate_tokens.md)
- [estimate_message_tokens](estimate_message_tokens.md)
- [clamp_message_content](clamp_message_content.md)
- [strip_context_boundary](strip_context_boundary.md)
- [render_context_boundary_block](render_context_boundary_block.md)
<!-- OMEN:SEE_ALSO:END -->
