## allow_session_command

**Syntax:**
```rs
pub async fn allow_session_command(&self, cmd_base: &str) -> bool
```

**Description:**
Checks if the provided command base is already in the session's allowed list. If not found, it adds the command to the list and returns `true`.

**Parameters:**
- `cmd_base` — The string identifier of the command being checked or added.

**Returns:**
`false` if the command was already present in the list; `true` if the command was successfully added.

**Example:**
```rs
// Assuming 'bus' is an instance of the struct containing this method
let result = bus.allow_session_command("start").await;
if result {
    println!("Command allowed and registered.");
} else {
    println!("Command already exists in session.");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CommandBus](CommandBus.md)
- [execute_tool_call](execute_tool_call.md)
- [new](new.md)
- [set_session](set_session.md)
- [set_llm_model](set_llm_model.md)
<!-- OMEN:SEE_ALSO:END -->
