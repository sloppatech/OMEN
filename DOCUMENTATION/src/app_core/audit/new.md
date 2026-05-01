## new

**Syntax:**
```rs
pub fn new(path: PathBuf) -> Self
```

**Description:**
Creates a new `Audit` instance and spawns an asynchronous background task to handle log file writing. The task opens the specified file in append mode and persists incoming audit entries as JSON lines.

**Parameters:**
- `path` — A `PathBuf` specifying the location of the audit log file to create or open.

**Returns:**
An instance of `Audit` containing a sender channel (`mpsc::Sender<AuditEntry>`) for submitting new audit records to the background writer.

**Example:**
```rs
let audit = Audit::new(PathBuf::from("./logs/audit.log"));
// Use audit.send(entry) to log entries asynchronously
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [AuditEntry](AuditEntry.md)
- [AuditLogger](AuditLogger.md)
- [log](log.md)
<!-- OMEN:SEE_ALSO:END -->
