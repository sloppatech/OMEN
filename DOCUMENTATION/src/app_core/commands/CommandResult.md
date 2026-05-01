## CommandResult

**Syntax:**
```rs
pub enum CommandResult {
    Unit,
    ToolExecution {
        result: String,
        elapsed: Duration,
    },
    ChatStream {
        tool_calls: Vec<crate::agent::tools::ToolCall>,
        finish_reason: Option<String>,
    },
}
```

**Description:**
Represents the possible outcomes of a command execution within the core application. It distinguishes between commands with no return value, those executing tools, and active chat streaming sessions.

**Parameters:**
- `Unit` — Indicates a command that completed successfully without returning data or errors.
- `ToolExecution` — Represents a command where a tool was executed, containing its output string and execution duration.
  - `result`: The raw output string from the executed tool.
  - `elapsed`: The time taken to execute the tool (Duration).
- `ChatStream` — Represents an ongoing chat stream session involving tool calls.
  - `tool_calls`: A vector of pending or processed tool call objects.
  - `finish_reason`: An optional string explaining why the streaming interaction ended, if applicable.

**Example:**
```rs
// Handling a ToolExecution result
match command_result {
    CommandResult::Unit => println!("Command finished."),
    CommandResult::ToolExecution { result, elapsed } => println!("Output: {}, Time: {:?}", result, elapsed),
    _ => {} // Handle ChatStream or other cases
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [tool_result](tool_result.md)
- [AgentCommand](AgentCommand.md)
<!-- OMEN:SEE_ALSO:END -->
