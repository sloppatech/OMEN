## AuditLogLine

**Syntax:**
```rs
pub struct AuditLogLine {
    pub timestamp: String,
    pub category: String,
    pub entry: String,
}
```

**Description:**
Represents a single record in the health audit log, encapsulating the time of occurrence, the event category, and the specific log message. It serves as the fundamental data structure for tracking application health events.

**Parameters:**
- `timestamp` — The date and time when the log entry was generated (formatted as a String).
- `category` — The classification or type of the audit event (e.g., "Startup", "Shutdown", "Error").
- `entry` — The descriptive text detailing the specific action or status change.

**Returns:**
N/A (Struct definition)

**Example:**
```rs
let log_line = AuditLogLine {
    timestamp: String::from("2023-10-27T14:30:00Z"),
    category: String::from("HealthCheck"),
    entry: String::from("System heartbeat successful"),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [FsHealthLogRepo](FsHealthLogRepo.md)
- [tail_audit_log](tail_audit_log.md)
<!-- OMEN:SEE_ALSO:END -->
