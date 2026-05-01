[PROMPT INJECTION WARNING] Pattern detected: system_prompt



## build_paged_messages

**Syntax:**
```rs
pub(super) async fn build_paged_messages(&mut self) -> Result<Vec<Message>>
```

**Description:**
Constructs a condensed list of messages from the session history that fits within the configured context token limit. It employs an eviction strategy to remove older messages, optionally summarizes the discarded content, and ensures the system prompt remains intact.

**Returns:**
A `Result` containing a vector of `Message` objects representing the optimized conversation window suitable for context submission.

**Example:**
```rs
// Usage within a session loop to prepare context before sending to an LLM
let messages = session.build_paged_messages().await?;
if let Err(e) = llm_client.send(messages).await {
    log::error!("LLM send failed: {}", e);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [estimate_message_tokens](estimate_message_tokens.md)
- [clamp_message_content](clamp_message_content.md)
- [update_context_summary](update_context_summary.md)
- [keep_recent_cut_index](keep_recent_cut_index.md)
- [record_file_read](record_file_read.md)
- [record_file_modified](record_file_modified.md)
- [pressure_compact_history](pressure_compact_history.md)
- [estimated_context_fill_pct](estimated_context_fill_pct.md)
<!-- OMEN:SEE_ALSO:END -->
