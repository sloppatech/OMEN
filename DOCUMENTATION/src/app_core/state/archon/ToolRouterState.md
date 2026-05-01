## ToolRouterState

**Syntax:**
```rs
pub struct ToolRouterState {
    pub session_id: String,
    pub intent: String,
    pub tool_count: usize,
}
```

**Description:**
Represents the runtime state for the Archon tool router module. Maintains session identification, current processing intent, and available tool capacity metrics required during execution.

**Example:**
```rs
let state = ToolRouterState {
    session_id: "sess_01".to_string(),
    intent: "tool_selection".to_string(),
    tool_count: 3,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ArchonState](ArchonState.md)
- [StructuredContextState](StructuredContextState.md)
- [McpServerInfo](McpServerInfo.md)
- [DocProgressState](DocProgressState.md)
- [DocSummaryState](DocSummaryState.md)
- [ToolCallEntry](ToolCallEntry.md)
- [new](new.md)
- [apply](apply.md)
<!-- OMEN:SEE_ALSO:END -->
