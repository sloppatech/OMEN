## split_stdout_stderr

**Syntax:**
```rs
fn split_stdout_stderr(result: &str) -> (String, String, Option<i32>)
```

**Description:**
Parses a combined log result string into its constituent parts: standard output (STDOUT), standard error (STDERR), and an optional integer exit code.

**Parameters:**
- `result` — The raw string containing the combined execution results, potentially including markers like `EXIT_CODE:`, `STDOUT:`, and `STDERR:`.

**Returns:**
A tuple containing three elements:
1. The extracted STDOUT content (`String`).
2. The extracted STDERR content (`String`).
3. The parsed exit code (`Option<i32>`), or `None` if no exit code was found.

**Example:**
```rs
let result = "EXIT_CODE:0\nSTDOUT:\nSuccess message.\n\nSTDERR:\nWarning details.";
let (stdout, stderr, code) = split_stdout_stderr(result);

// stdout is "Success message."
// stderr is "Warning details."
// code is Some(0)
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [CommandBus](CommandBus.md)
- [execute_tool_call](execute_tool_call.md)
- [set_session](set_session.md)
- [set_llm_model](set_llm_model.md)
- [set_session_async](set_session_async.md)
- [set_session_on_arc](set_session_on_arc.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
