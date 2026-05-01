## tail_audit_log

**Syntax:**
```rs
async fn tail_audit_log(&self, max_lines: usize) -> Result<Vec<AuditLogLine>, DomainError>
```

**Description:**
Reads the audit log file and returns the most recent `max_lines` successfully parsed as `AuditLogLine`. If the file does not exist, it returns an empty vector; other I/O errors result in a fatal domain error.

**Parameters:**
- `max_lines` — The maximum number of lines to return. Automatically clamped to at least 1 if 0 is passed.

**Returns:**
A `Result` containing a vector of the most recent log entries, or a `DomainError::Fatal` if an unexpected I/O error occurs during reading or parsing fails silently (skipping invalid JSON).

**Example:**
```rs
// Retrieve the last 10 audit log entries asynchronously.
let logs = health_log.tenant.tail_audit_log(10).await?;
println!("Found {} new entries.", logs.len());
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [AuditLogLine](AuditLogLine.md)
- [FsHealthLogRepo](FsHealthLogRepo.md)
<!-- OMEN:SEE_ALSO:END -->
