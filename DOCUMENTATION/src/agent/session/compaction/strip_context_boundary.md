## strip_context_boundary

**Syntax:**
```rs
pub(super) fn strip_context_boundary(summary: &str) -> &str;
```

**Description:**
Strips the trailing "Context boundary" marker and any subsequent content from a summary string. If the summary begins with this marker, it returns an empty string.

**Parameters:**
- `summary` — The input string potentially containing a context boundary header to be stripped.

**Returns:**
The trimmed version of the input string excluding the "## Context boundary" line and everything after it.

**Example:**
```rs
// Input: "Summary text\n\n## Context boundary"
// Output: "Summary text"

// Input: "## Context boundary"
// Output: ""
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [record_file_read](record_file_read.md)
- [record_file_modified](record_file_modified.md)
- [pressure_compact_history](pressure_compact_history.md)
- [estimated_context_fill_pct](estimated_context_fill_pct.md)
- [estimate_tokens](estimate_tokens.md)
- [estimate_message_tokens](estimate_message_tokens.md)
- [clamp_message_content](clamp_message_content.md)
- [render_context_boundary_block](render_context_boundary_block.md)
<!-- OMEN:SEE_ALSO:END -->
