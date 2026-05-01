## execute_with_result

**Syntax:**
```rs
pub async fn execute_with_result(&self, command: AgentCommand) -> Result<CommandResult, DomainError>
```

**Description:**
Asynchronously executes an `AgentCommand` and returns the resulting action or state change. It handles tool execution, streaming chat completion with tool call parsing, session initialization, generation cancellation, and delegates other commands to a standard executor.

**Parameters:**
- `command` — The specific operation request (e.g., execute a tool, start/chat stream, or cancel) wrapped in an `AgentCommand` enum.

**Returns:**
A `Result<CommandResult, DomainError>` containing:
- `ToolExecution`: On successful tool execution with the result and elapsed time.
- `ChatStream`: After streaming completes (with parsed tool calls and finish reason).
- `Unit`: For start chat or cancel operations.
- Or a `DomainError` if a fatal error occurs during streaming or session handling.

**Example:**
```rs
let command = AgentCommand::ExecuteTool { tool_call: my_tool_call };
match agent.execute_with_result(command).await {
    Ok(CommandResult::ToolExecution { result, elapsed }) => println!("Took {}ms", elapsed),
    Err(e) => eprintln!("Fatal error: {}", e),
    _ => {}
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [execute_tool_call](execute_tool_call.md)
- [new](new.md)
- [execute](execute.md)
- [session_arc](session_arc.md)
- [parse_tool_calls](parse_tool_calls.md)
- [tools](tools.md)
- [CommandBus](CommandBus.md)
<!-- OMEN:SEE_ALSO:END -->
