## none

**Syntax:**
```rs
pub fn none() -> Self;
```

**Description:**
Creates a new instance of the Archon state with the `is_none` flag set to true, representing an uninitialized or null condition. All other fields are initialized via their default implementations.

**Returns:**
A new self-instance where `is_none` is true and remaining fields use default values.

**Example:**
```rs
let archon = Archon::none();
assert!(archon.is_none);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [is_none](is_none.md)
- [ArchonState](ArchonState.md)
- [StructuredContextState](StructuredContextState.md)
- [ToolRouterState](ToolRouterState.md)
- [McpServerInfo](McpServerInfo.md)
- [DocProgressState](DocProgressState.md)
- [DocSummaryState](DocSummaryState.md)
- [ToolCallEntry](ToolCallEntry.md)
<!-- OMEN:SEE_ALSO:END -->
