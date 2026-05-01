## check_epistemic_integrity

**Syntax:**
```rs
fn check_epistemic_integrity(path: &str, old_content: &str, new_content: &str) -> anyhow::Result<()>
```

**Description:**
Validates proposed file modifications to prevent the accidental removal of critical epistemic integrity markers, domain event variants, and configuration sections. Enforces compliance with ADR 0019 by blocking changes that would compromise the epistemic substrate or audit trail.

**Parameters:**
- `path` — The file path being modified, used to scope guard checks.
- `old_content` — The original file content before the proposed change.
- `new_content` — The proposed modified file content.

**Returns:**
Returns `Ok(())` if all integrity guards pass. Returns an `Err` with a descriptive message if a guarded marker, event, or config section is removed without proper handling.

**Example:**
```rs
check_epistemic_integrity("src/events.rs", old_content, new_content)?;
```
