## synthesize_lessons_from_audit

**Syntax:**
```rs
pub fn synthesize_lessons_from_audit(max_lines: usize) -> Vec<String>
```

**Description:**
Reads the tail of the epistemic audit log and aggregates counts of specific validation, policy, and verification events. It then generates a list of summary messages indicating observed guard activations, de-escalations, rejections, or overrides.

**Parameters:**
- `max_lines` — The maximum number of recent log entries to analyze. Older entries are ignored.

**Returns:**
A `Vec<String>` containing generated lesson messages based on the analyzed events. Returns an empty vector if the log file is unreadable or contains no matching events.

**Example:**
```rs
let lessons = synthesize_lessons_from_audit(100);
for lesson in lessons {
    println!("{}", lesson);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [audit_log_path](audit_log_path.md)
- [run_and_persist_epistemic_lessons](run_and_persist_epistemic_lessons.md)
<!-- OMEN:SEE_ALSO:END -->
