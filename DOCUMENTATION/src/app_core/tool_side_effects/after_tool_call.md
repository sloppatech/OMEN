## after_tool_call

**Syntax:**
```rs
pub async fn after_tool_call(
    tool_call: &ToolCall,
    result: &str,
    elapsed_ms: u64,
    session_id: Option<&str>,
    session: Option<&Arc<TokioMutex<Session>>>,
    config: &Config,
)
```

**Description:**
Executes post-processing logic after a tool call completes, including artifact tracking for SCP builds and file activity recording within sessions. Handles special cases for scp_build output parsing, read_file tracking, and selfmod_apply plan application.

**Parameters:**
- `tool_call` — Reference to the ToolCall that was executed, containing name and arguments
- `result` — The result string from tool execution (checked for error prefix)
- `elapsed_ms` — Time elapsed in milliseconds since call began (currently unused)
- `session_id` — Optional session identifier; if None or result starts with "Error: ", early return occurs
- `session` — Optional Arc<Mutex<Session>> for recording file activity across compaction boundaries
- `config` — Configuration object used for artifact upsertion and plan retrieval

**Returns:**
None (async function, void)

**Example:**
```rs
// Record file read activity after tool execution
after_tool_call(
    &tool_call,
    "file content",
    150,
    Some("session-123"),
    session_ref,
    config,
).await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PlannedChange](PlannedChange.md)
<!-- OMEN:SEE_ALSO:END -->
