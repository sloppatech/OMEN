## tail_audit_log

**Syntax:**
```rs
async fn tail_audit_log(&self, max_lines: usize) -> Result<Vec<crate::app_core::health_logs::AuditLogLine>, DomainError>
```

**Description:**
Retrieves the last `max_lines` entries from the internal audit log buffer. Ensures a minimum of one line is returned if the requested count exceeds the current buffer size or is zero.

**Parameters:**
- `max_lines` — The maximum number of log lines to return. Automatically clamped to at least 1.

**Returns:**
A vector containing the most recent audit log lines, or a `DomainError` if retrieval fails (though the implementation primarily returns Ok on success).

**Example:**
```rs
// Retrieve up to 50 recent audit log entries
let logs = app_context.tail_audit_log(50).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockHealthLogs](MockHealthLogs.md)
- [MockLlm](MockLlm.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
- [load_model](load_model.md)
<!-- OMEN:SEE_ALSO:END -->
