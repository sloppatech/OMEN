## extract_diagnostics

**Syntax:**
```rs
fn extract_diagnostics(output: &str, include_warnings: bool) -> String
```

**Description:**
Parses compiler output to filter and return only error messages, fatal errors, and optionally warnings. It includes the associated file location line (starting with `-->`) immediately following each diagnostic message.

**Parameters:**
- `output` — The raw compiler or tool output string containing potential diagnostics.
- `include_warnings` — A boolean flag indicating whether warning lines starting with `warning[` should be included in the result.

**Returns:**
A single string containing the filtered diagnostics, separated by newlines. Warning messages are excluded if `include_warnings` is false, and "aborting due to" error messages are ignored.

**Example:**
```rs
let raw_output = r#"error[E0308]: mismatched types
--> src/main.rs:10:5
  |
fatal: compilation failed
warning[deprecated]: use of deprecated function"#;

// Returns only the error and fatal message, excluding the warning
let filtered = extract_diagnostics(raw_output, false);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ChangeRecord](ChangeRecord.md)
- [SelfModApplyTool](SelfModApplyTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
- [ensure_command_allowed](ensure_command_allowed.md)
- [atomic_write](atomic_write.md)
<!-- OMEN:SEE_ALSO:END -->
