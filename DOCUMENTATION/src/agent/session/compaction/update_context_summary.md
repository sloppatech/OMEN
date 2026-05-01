## update_context_summary

**Syntax:**
```rs
async fn update_context_summary(&mut self, evicted: &[Message]) -> Result<()>
```

**Description:**
Generates a compact, structured summary of the conversation by integrating recently evicted messages and updates the session's context state. It prompts an AI model to output a specific four-section format (Goal, Progress, Decisions, Next Steps) and applies persistent formatting boundaries before saving.

**Parameters:**
- `evicted` — A slice of `Message` objects that were removed from the active session window due to compaction; these are summarized for context retention.

**Returns:**
Description of the return value (functions only).
This function returns a `Result<()>`, where `Ok(())` indicates successful processing, or an error if the LLM call fails or no summary is generated.

**Example:**
```rs
// Minimal usage example within an async context
session.update_context_summary(&evicted_messages).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [strip_context_boundary](strip_context_boundary.md)
- [render_context_boundary_block](render_context_boundary_block.md)
- [snapshot_and_reset_file_activity](snapshot_and_reset_file_activity.md)
- [record_file_read](record_file_read.md)
- [record_file_modified](record_file_modified.md)
- [pressure_compact_history](pressure_compact_history.md)
- [estimated_context_fill_pct](estimated_context_fill_pct.md)
- [estimate_tokens](estimate_tokens.md)
<!-- OMEN:SEE_ALSO:END -->
