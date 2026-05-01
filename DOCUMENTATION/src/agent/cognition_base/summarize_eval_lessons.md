## summarize_eval_lessons

**Syntax:**
```rs
fn summarize_eval_lessons() -> Vec<String>
```

**Description:**
Retrieves a batch of cognition lessons synchronously and formats each entry for consumption by logging or UI components.

**Returns:**
A vector of formatted strings, where each element contains the lesson text followed by its source ID and run ID enclosed in brackets.

**Example:**
```rs
let lessons = crate::agent::cognition_base::summarize_eval_lessons();
for lesson in &lessons {
    println!("{}", lesson);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [inject_if_missing](inject_if_missing.md)
- [build_section](build_section.md)
- [short_hash](short_hash.md)
- [summarize_adrs](summarize_adrs.md)
- [tool_signatures](tool_signatures.md)
<!-- OMEN:SEE_ALSO:END -->
