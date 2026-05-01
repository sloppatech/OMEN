## tool_result

**Syntax:**
```rs
pub fn tool_result(&self) -> Option<&str>
```

**Description:**
Retrieves the result string from a successful tool execution command. Returns `Some(result)` if the command is in the `ToolExecution` state, otherwise returns `None`.

**Parameters:**
- None (instance method on `CommandResult`)

**Returns:**
An optional reference to the result string contained within the command, or `None` if no tool executed successfully.

**Example:**
```rs
// Assuming 'cmd' is a CommandResult value
if let Some(res) = cmd.tool_result() {
    println!("Tool output: {}", res);
} else {
    println!("No tool result available.");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CommandResult](CommandResult.md)
- [AgentCommand](AgentCommand.md)
<!-- OMEN:SEE_ALSO:END -->
