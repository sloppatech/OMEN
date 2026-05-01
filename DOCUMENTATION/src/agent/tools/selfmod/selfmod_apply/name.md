## name

**Syntax:**
```rs
fn name(&self) -> &str
```

**Description:**
Returns the unique identifier string for this self-modification tool instance.

**Returns:**
A reference to the static string literal "selfmod_apply".

**Example:**
```rs
let tool_name = my_tool.name();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ChangeRecord](ChangeRecord.md)
- [SelfModApplyTool](SelfModApplyTool.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
- [extract_diagnostics](extract_diagnostics.md)
- [ensure_command_allowed](ensure_command_allowed.md)
- [atomic_write](atomic_write.md)
<!-- OMEN:SEE_ALSO:END -->
