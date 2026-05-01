## FsHealthLogRepo

**Syntax:**
```rs
pub struct FsHealthLogRepo {
    pub audit_path: PathBuf,
}
```

**Description:**
Represents a repository for health logs stored on the local file system. It encapsulates the configuration path where audit trails are persisted.

**Parameters:**
- `audit_path` — The `PathBuf` specifying the directory or file location used to store audit log entries.

**Example:**
```rs
// Initialize a new FsHealthLogRepo with a specific path
let repo = FsHealthLogRepo {
    audit_path: PathBuf::from("/var/log/health_audit"),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [AuditLogLine](AuditLogLine.md)
- [tail_audit_log](tail_audit_log.md)
<!-- OMEN:SEE_ALSO:END -->
