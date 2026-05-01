## pressure_compact_history

**Syntax:**
```rs
pub async fn pressure_compact_history(&mut self, target_pct: usize) -> Result<usize>
```

**Description:**
Performs compaction on the conversation history to ensure token usage stays within a calculated budget derived from `target_pct`. It evicts older messages and updates the context summary when necessary to free up space.

**Parameters:**
- `target_pct` — The target percentage of the available context budget (clamped between 10% and 95%) that should be used for history tokens.

**Returns:**
The number of message entries removed from the history (`usize`), or `Ok(0)` if no compaction was required.

**Example:**
```rs
// Compact history to use approximately 70% of the available context budget
let count = session.pressure_compact_history(70).await?;
println!("Evicted {} messages", count);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [estimate_message_tokens](estimate_message_tokens.md)
- [update_context_summary](update_context_summary.md)
- [keep_recent_cut_index](keep_recent_cut_index.md)
- [record_file_read](record_file_read.md)
- [record_file_modified](record_file_modified.md)
- [estimated_context_fill_pct](estimated_context_fill_pct.md)
- [estimate_tokens](estimate_tokens.md)
- [clamp_message_content](clamp_message_content.md)
<!-- OMEN:SEE_ALSO:END -->
