## AuditLogLineRaw

**Syntax:**
```rs
pub struct AuditLogLineRaw {
    pub timestamp: String,
    pub category: String,
    pub entry: Value,
}
```

**Description:**
Represents a raw line of data from an audit log entry. It encapsulates the time of occurrence, the classification of the event, and the associated payload data.

**Fields:**
- `timestamp` — A string containing the ISO 8601 formatted timestamp when the event occurred.
- `category` — A string identifying the logical category or type of the audit entry (e.g., "security", "system").
- `entry` — The core data payload for the log, stored as a generic `Value` variant to allow flexible JSON-like structures.

**Example:**
```rs
// Example usage in Rust (context provided)
use serde_json::json;

let raw_line = AuditLogLineRaw {
    timestamp: "2023-10-27T14:30:00Z".to_string(),
    category: "security".to_string(),
    entry: json!({ "action": "login", "user_id": 123 }),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [AuditLogLine](AuditLogLine.md)
- [FsHealthLogRepo](FsHealthLogRepo.md)
- [tail_audit_log](tail_audit_log.md)
- [tail_audit_log_stringifies_structured_entries](tail_audit_log_stringifies_structured_entries.md)
<!-- OMEN:SEE_ALSO:END -->
