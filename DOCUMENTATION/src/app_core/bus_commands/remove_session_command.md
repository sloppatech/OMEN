## remove_session_command

**Syntax:**
```rs
pub async fn remove_session_command(&self, cmd_base: &str)
```

**Description:**
Removes a specified command base string from the list of allowed session commands within the security context. This operation is asynchronous and requires exclusive write access to the security state.

**Parameters:**
- `cmd_base` — The command identifier string to be removed from the allowed commands list.

**Returns:**
None (Void).

**Example:**
```rs
// Assuming `app_core` is an instance of the context struct:
await app_core.remove_session_command("shutdown");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CommandBus](CommandBus.md)
- [execute_tool_call](execute_tool_call.md)
- [new](new.md)
- [set_session](set_session.md)
- [set_llm_model](set_llm_model.md)
<!-- OMEN:SEE_ALSO:END -->
