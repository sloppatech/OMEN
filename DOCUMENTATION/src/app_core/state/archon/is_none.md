## is_none

**Syntax:**
```rs
pub fn is_none(&self) -> bool
```

**Description:**
Checks if the current state instance represents a "none" or empty condition. It returns `true` when the internal flag indicates no active data, and `false` otherwise.

**Parameters:**
- None (instance method).

**Returns:**
`bool` — `true` if the state is none; `false` otherwise.

**Example:**
```rs
let state = ArchonState::new();
if state.is_none() {
    println!("No data loaded yet.");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ArchonState](ArchonState.md)
- [StructuredContextState](StructuredContextState.md)
- [ToolRouterState](ToolRouterState.md)
- [McpServerInfo](McpServerInfo.md)
- [DocProgressState](DocProgressState.md)
- [DocSummaryState](DocSummaryState.md)
- [ToolCallEntry](ToolCallEntry.md)
- [new](new.md)
<!-- OMEN:SEE_ALSO:END -->
