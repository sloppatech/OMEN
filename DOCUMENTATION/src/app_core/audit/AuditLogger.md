## AuditLogger

**Syntax:**
```rs
pub struct AuditLogger {
    sender: mpsc::Sender<AuditEntry>,
}
```

**Description:**
A wrapper type that holds a multi-producer single-consumer (mpsc) channel sender for transmitting audit entries. It serves as the primary interface for logging events within the application core.

**Parameters:**
- `sender` — The `mpsc::Sender<AuditEntry>` used to queue and transmit audit records asynchronously.

**Returns:**
None (struct definition).

**Example:**
```rs
let (tx, rx) = mpsc::channel();
let logger = AuditLogger { sender: tx };
// Use logger.sender.send(entry) to log an event
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [AuditEntry](AuditEntry.md)
- [new](new.md)
- [log](log.md)
<!-- OMEN:SEE_ALSO:END -->
