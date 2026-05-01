## ensure_command_allowed

**Syntax:**
```rs
fn ensure_command_allowed(security: &SecurityConfig, cmd: &str) -> anyhow::Result<()>
```

**Description:**
Validates whether a given command string is permitted by the provided security configuration. It checks both global and session-specific allowlists, returning an error if the command is not found in either list.

**Parameters:**
- `security` — A reference to the `SecurityConfig` containing the lists of allowed commands.
- `cmd` — The command string to validate against the allowlists.

**Returns:**
An empty `Ok(())` result if the command is allowed; otherwise, an error describing that the command was not permitted.

**Example:**
```rs
// Check if a command is safe before execution
ensure_command_allowed(&config, "ls -la")?;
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
- [atomic_write](atomic_write.md)
<!-- OMEN:SEE_ALSO:END -->
