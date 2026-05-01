## is_compressible_tool

**Syntax:**
```rs
fn is_compressible_tool(name: &str) -> bool
```

**Description:**
Checks if a given command name belongs to a predefined list of tools that are considered compressible for optimization purposes.

**Parameters:**
- `name` — The string name of the tool or command to check.

**Returns:**
Returns `true` if the provided `name` matches one of the known compressible tools ("execute_command", "git_log", "git_status", "file_diff"), otherwise returns `false`.

**Example:**
```rs
let is_compressible = is_compressible_tool("git_status"); // true
let is_not_compressible = is_compressible_tool("unknown_tool"); // false
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CommandBus](CommandBus.md)
- [execute_tool_call](execute_tool_call.md)
- [new](new.md)
- [set_session](set_session.md)
- [set_llm_model](set_llm_model.md)
- [set_session_async](set_session_async.md)
- [set_session_on_arc](set_session_on_arc.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
