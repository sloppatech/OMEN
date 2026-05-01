## log

**Syntax:**
```rs
pub async fn log<T: Serialize>(&self, category: &str, entry: &T)
```

**Description:**
Asynchronously logs an audit entry by serializing the provided data and sending it to the audit sender. If serialization fails, the error message is wrapped in a string value instead of discarding the data.

**Parameters:**
- `category` — A string slice identifying the category or type of the audit event.
- `entry` — The generic data item (implementing `Serialize`) to be recorded in the audit log.

**Example:**
```rs
await app_core.log("user_login", &UserEvent { user_id: 123, ip: "192.168.0.1" });
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [AuditEntry](AuditEntry.md)
- [AuditLogger](AuditLogger.md)
- [new](new.md)
<!-- OMEN:SEE_ALSO:END -->
