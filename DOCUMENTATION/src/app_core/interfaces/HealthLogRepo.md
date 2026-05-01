## HealthLogRepo

**Syntax:**
```rs
pub trait HealthLogRepo: Send + Sync {
    async fn tail_audit_log(
        &self,
        max_lines: usize,
    ) -> Result<Vec<crate::app_core::health_logs::AuditLogLine>, DomainError>;
}
```

**Description:**
Defines the interface for retrieving a subset of recent audit log entries. Implementors must provide thread-safe asynchronous access to health logs.

**Parameters:**
- `max_lines` — The maximum number of log lines to retrieve from the end of the log.

**Returns:**
- A `Result` containing a vector of `AuditLogLine` objects if successful, or a `DomainError` describing the failure condition.

**Example:**
```rs
// Usage within an async function
let logs = repo.tail_audit_log(10).await?;
for line in logs {
    println!("{}", line.message);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DomainError](DomainError.md)
- [fmt](fmt.md)
- [from](from.md)
- [StreamEvent](StreamEvent.md)
- [LlmModelInfo](LlmModelInfo.md)
- [LlmProvider](LlmProvider.md)
- [StorageRepo](StorageRepo.md)
- [Indexer](Indexer.md)
<!-- OMEN:SEE_ALSO:END -->
