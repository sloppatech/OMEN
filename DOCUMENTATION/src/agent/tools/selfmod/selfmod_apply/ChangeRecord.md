## ChangeRecord

**Syntax:**
```rs
pub struct ChangeRecord {
    pub path: String,
    pub new_content: String,
    pub old_hash: String,
}
```

**Description:**
Represents a single file modification record containing the target path, the proposed new content, and the hash of the original content. Used to validate and track changes applied by self-modifying tools.

**Parameters:**
- `path` — The absolute or relative filesystem path to the file being modified.
- `new_content` — The string content that will be written to the file upon application.
- `old_hash` — The cryptographic hash (e.g., SHA-256) of the file's content before modification, used for integrity verification.

**Example:**
```rs
let record = ChangeRecord {
    path: "/etc/config.txt".to_string(),
    new_content: "new value\n".to_string(),
    old_hash: "a1b2c3d4e5f6...".to_string(),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SelfModApplyTool](SelfModApplyTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
- [extract_diagnostics](extract_diagnostics.md)
- [ensure_command_allowed](ensure_command_allowed.md)
- [atomic_write](atomic_write.md)
<!-- OMEN:SEE_ALSO:END -->
