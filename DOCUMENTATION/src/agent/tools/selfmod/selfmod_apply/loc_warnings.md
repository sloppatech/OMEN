## loc_warnings

**Syntax:**
```rs
fn loc_warnings(changes: &[ChangeRecord]) -> Vec<String>
```

**Description:**
Inspects a list of file modifications and generates warnings for Rust source files that exceed a predefined line count threshold. This aids in identifying files that may require refactoring or splitting to maintain codebase health.

**Parameters:**
- `changes` — A slice of `ChangeRecord` structs representing file modifications to evaluate.

**Returns:**
A `Vec<String>` containing formatted warning messages for `.rs` files whose new content exceeds 800 lines. Returns an empty vector if no files exceed the threshold.

**Example:**
```rs
let warnings = loc_warnings(&applied_changes);
for warn in warnings {
    eprintln!("{}", warn);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ChangeRecord](ChangeRecord.md)
- [SelfModApplyTool](SelfModApplyTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
- [extract_diagnostics](extract_diagnostics.md)
- [ensure_command_allowed](ensure_command_allowed.md)
<!-- OMEN:SEE_ALSO:END -->
