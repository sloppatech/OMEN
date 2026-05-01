## AuditEntry

**Syntax:**
```rs
struct AuditEntry {
    timestamp: String,
    category: String,
    entry: Value,
}
```

**Description:**
Represents a single log record within the application audit system. It encapsulates the time of occurrence, a logical grouping for the event, and the specific data payload associated with that event.

**Parameters:**
- `timestamp` — The date and time string when the audit event occurred.
- `category` — A string identifier categorizing the type or source of the audit entry.
- `entry` — The core data value containing details about the event (e.g., user action, status change).

**Example:**
```rs
// minimal usage example
let log = AuditEntry {
    timestamp: "2023-10-27T14:00:00Z".to_string(),
    category: "security".to_string(),
    entry: Value::String("User login successful".to_string()),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [AuditLogger](AuditLogger.md)
- [new](new.md)
- [log](log.md)
<!-- OMEN:SEE_ALSO:END -->
