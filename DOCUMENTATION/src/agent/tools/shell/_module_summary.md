# Module: `src/agent/tools/shell`

## Purpose
Provides a secure interface for executing shell commands within an agent environment, enforcing strict security allowlists and defining input requirements via JSON schema validation.

## Architecture
The `ShellTool` struct defines the core tool interface, encapsulating logic to validate inputs against global and session-specific permissions before execution. The `execute_command.rs` module implements this logic through distinct entry point functions: `name` for identification, `description` for metadata retrieval, `schema` for input validation rules (requiring a "command" string), and `execute` for the actual process spawning with combined stdout/stderr capture.

## Key Components

| Name | Kind | Role |
|------|------|------|
| [`description`](execute_command/description.md) | `fn` | Retrieves the metadata string that defines the purpose and execution constraints of this shell command tool. |
| [`execute`](execute_command/execute.md) | `fn` | Executes a shell command after validating it against security allowlists for both global and session-specific permissions. It returns the combined standard output and error streams from the executed process. |
| [`name`](execute_command/name.md) | `fn` | Retrieves the canonical identifier string for this tool instance. |
| [`schema`](execute_command/schema.md) | `fn` | Returns a JSON schema object defining the structure and requirements for executing shell commands. It specifies that the input must be an object containing a required string property named "command". |
| [`ShellTool`](execute_command/ShellTool.md) | `struct` | Defines a tool interface for executing shell commands within the agent environment. |

## Dependencies
- None extracted.


## Entry Points
- `name()`: Returns the canonical identifier string for the tool instance. - `description()`: Retrieves the purpose and execution constraints metadata string. - `schema()`: Returns the JSON schema object defining the required "command" property structure. - `execute()`: Validates permissions against allowlists and executes the shell command, returning combined output streams.
