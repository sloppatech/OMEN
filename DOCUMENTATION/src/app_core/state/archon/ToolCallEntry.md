## ToolCallEntry

**Syntax:**
```rs
pub struct ToolCallEntry {
    pub name: String,
    pub status: String,
    pub elapsed_ms: Option<u64>,
}
```

**Description:**  
Records metadata about tool execution state and timing information.

**Parameters:**  
- `name` — Identifier of the invoked tool/operation.  
- `status` — Current operational state (e.g., "in_progress", "completed").  
- `elapsed_ms` — Optional execution duration in milliseconds (None if not recorded).  

**Example:**
```rs
// Create a completed tool call record
let entry = ToolCallEntry {
    name: String::from("calculate_sum"),
    status: String::from("success"),
    elapsed_ms: Some(150),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ArchonState](ArchonState.md)
- [StructuredContextState](StructuredContextState.md)
- [ToolRouterState](ToolRouterState.md)
- [McpServerInfo](McpServerInfo.md)
- [DocProgressState](DocProgressState.md)
- [DocSummaryState](DocSummaryState.md)
- [new](new.md)
- [apply](apply.md)
<!-- OMEN:SEE_ALSO:END -->
