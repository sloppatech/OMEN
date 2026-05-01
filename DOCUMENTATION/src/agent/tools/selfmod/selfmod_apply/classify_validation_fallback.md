## classify_validation_fallback

**Syntax:**
```rs
fn classify_validation_fallback(changes: &[ChangeRecord], fallback: Vec<String>) -> Vec<String>
```

**Description:**
Determines the appropriate validation commands to run based on the modified files. It returns a specialized build and lint command set when all changes are confined to test directories, otherwise returning the provided default commands.

**Parameters:**
- `changes` — Slice of `ChangeRecord` objects representing the current set of file modifications to analyze.
- `fallback` — Default vector of command strings to use when no specialized validation criteria are met.

**Returns:**
A `Vec<String>` containing the list of shell commands to execute for validation.

**Example:**
```rs
let commands = classify_validation_fallback(&current_changes, vec!["cargo test".to_string()]);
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
