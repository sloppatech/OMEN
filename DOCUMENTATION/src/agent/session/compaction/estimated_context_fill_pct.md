## estimated_context_fill_pct

**Syntax:**
```rs
pub fn estimated_context_fill_pct(&self) -> usize;
```

**Description:**
Calculates the percentage of the configured context budget currently consumed by historical messages and optional conversation summaries. This metric is used to determine how much remaining space exists for new input tokens before hitting the limit.

**Parameters:**
- `&self` — The session instance containing the message history, context summary, and configuration settings.

**Returns:**
An unsigned integer representing the estimated fill percentage (0–100). A value of 100 or higher indicates the current context is at or over capacity relative to the safety-adjusted budget.

**Example:**
```rs
// Determine if there is room for new tokens before sending a message
if session.estimated_context_fill_pct() > 85 {
    println!("Warning: Context nearly full, consider clearing history.");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [estimate_message_tokens](estimate_message_tokens.md)
- [record_file_read](record_file_read.md)
- [record_file_modified](record_file_modified.md)
- [pressure_compact_history](pressure_compact_history.md)
- [estimate_tokens](estimate_tokens.md)
- [clamp_message_content](clamp_message_content.md)
- [strip_context_boundary](strip_context_boundary.md)
- [render_context_boundary_block](render_context_boundary_block.md)
<!-- OMEN:SEE_ALSO:END -->
