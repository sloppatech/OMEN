## audit_log_path

**Syntax:**
```rs
pub fn audit_log_path() -> std::path::PathBuf
```

**Description:**
Returns the filesystem path where the audit log is stored. If the configured health logs directory cannot be resolved, it gracefully falls back to the system's temporary directory.

**Returns:**
A `PathBuf` pointing to `audit.jsonl` within the resolved logs directory.

**Example:**
```rs
let path = audit_log_path();
// Initialize or append to the audit log using `path`
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [synthesize_lessons_from_audit](synthesize_lessons_from_audit.md)
- [run_and_persist_epistemic_lessons](run_and_persist_epistemic_lessons.md)
<!-- OMEN:SEE_ALSO:END -->
