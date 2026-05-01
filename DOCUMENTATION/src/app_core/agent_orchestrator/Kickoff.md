## Kickoff

**Syntax:**
```rs
pub enum Kickoff {
    UserInput { session_id: String, input: String },
    Continue { session_id: String },
    ToolResult { session_id: String, tool_call: ToolCall, result: String },
    ToolBatchResults { session_id: String, exchanges: Vec<(ToolCall, String)> },
}
```

**Description:**
Defines the distinct types of events that can trigger or update the agent orchestrator's execution cycle. Each variant encapsulates specific context such as session identifiers and interaction payloads.

**Parameters:**
- `UserInput` — Represents a new command initiated by a user, containing the `session_id` and the raw `input`.
- `Continue` — Signals a request to resume or continue an existing conversation flow using only the `session_id`.
- `ToolResult` — Indicates a single tool execution has completed, providing the `session_id`, the executed `tool_call`, and its textual `result`.
- `ToolBatchResults` — Indicates multiple tool executions have been processed together, providing the `session_id` and a vector of `(ToolCall, String)` pairs representing the exchanges.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [apply_selfmod_gating_to_allowlist](apply_selfmod_gating_to_allowlist.md)
- [run](run.md)
- [stream_until_pause](stream_until_pause.md)
<!-- OMEN:SEE_ALSO:END -->
