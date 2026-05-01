## keep_recent_cut_index

**Syntax:**
```rs
pub(super) fn keep_recent_cut_index(&self, keep_recent_tokens: usize, keep_last: usize) -> usize
```

**Description:**
Calculates the starting index for compacting chat history by determining how far back to retain messages while respecting token limits and user message constraints. Returns a minimum of 1 after clamping to valid range bounds.

**Parameters:**
- `keep_recent_tokens` — Maximum number of tokens to preserve when calculating the cut point
- `keep_last` — Minimum number of messages that must remain from the end of history

**Returns:**
Index position where compaction should begin, clamped between 1 and (history length - keep_last), never less than 1.

**Example:**
```rs
let cut_index = session.keep_recent_cut_index(5000, 3);
// Returns index to start truncating from when keeping recent tokens
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [estimate_message_tokens](estimate_message_tokens.md)
- [record_file_read](record_file_read.md)
- [record_file_modified](record_file_modified.md)
- [pressure_compact_history](pressure_compact_history.md)
- [estimated_context_fill_pct](estimated_context_fill_pct.md)
- [estimate_tokens](estimate_tokens.md)
- [clamp_message_content](clamp_message_content.md)
- [strip_context_boundary](strip_context_boundary.md)
<!-- OMEN:SEE_ALSO:END -->
