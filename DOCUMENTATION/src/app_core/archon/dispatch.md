## dispatch

**Syntax:**
```rs
pub async fn dispatch(&self, command: AgentCommand) -> Result<(), crate::app_core::interfaces::DomainError>
```

**Description:**
Executes an agent command through the system lifecycle by simulating state changes and logging audit trails. The method validates predictability before delegating the actual execution to the registered command bus.

**Parameters:**
- `command` — The `AgentCommand` instance representing the action to be performed.

**Returns:**
A `Result` indicating successful completion or a `DomainError` if execution fails or violates domain constraints.

**Example:**
```rs
// Assuming an Archon instance exists as 'archon'
let _ = archon.dispatch(my_command).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [command_bus](command_bus.md)
- [ArchonManager](ArchonManager.md)
- [new](new.md)
- [set_vectordb](set_vectordb.md)
- [run](run.md)
- [storage](storage.md)
<!-- OMEN:SEE_ALSO:END -->
