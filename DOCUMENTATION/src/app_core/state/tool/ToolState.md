## ToolState

**Syntax:**
```rs
pub struct ToolState {
    pub pending_tool_call: Option<ToolCall>,
    pub tool_confirm_index: usize,
    pub executing_tool_name: Option<String>,
    pub executing_tool_since: Option<Instant>,
    pub tool_call_log: Vec<ToolLogEntry>,
}
```

**Description:**
`ToolState` tracks the current lifecycle and history of tool interactions within the application core. It maintains pending calls, execution details including start time, and a chronological log of all tool events.

**Parameters:**
None (This is a struct definition).

**Example:**
```rs
// Initialize a new ToolState with an empty log
let state = ToolState {
    pending_tool_call: None,
    tool_confirm_index: 0,
    executing_tool_name: None,
    executing_tool_since: None,
    tool_call_log: Vec::new(),
};

// Access the current execution time if a tool is running
if let Some(start_time) = state.executing_tool_since {
    println!("Tool has been running for {:?}", start_time.elapsed());
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [default](default.md)
- [new](new.md)
- [push_to_log](push_to_log.md)
- [begin_tool](begin_tool.md)
- [end_tool](end_tool.md)
<!-- OMEN:SEE_ALSO:END -->
