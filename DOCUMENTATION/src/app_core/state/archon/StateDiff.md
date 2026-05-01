## StateDiff

**Syntax:**
```rs
pub struct StateDiff {
    model_name: Option<String>,
    is_loading: Option<bool>,
    session_started: bool,
    is_generating: Option<bool>,
    is_none: bool,
}
```

**Description:**
Represents the differences in application state for the Archon core. It tracks optional updates to the model name and generation flags alongside required boolean states indicating session status and data nullity.

**Parameters:**
- `model_name` — The name of the loaded model, if changed or absent.
- `is_loading` — Indicates whether a loading operation is currently in progress.
- `session_started` — A flag confirming that the current session has been initiated.
- `is_generating` — Specifies whether the system is actively generating content.
- `is_none` — A boolean indicating if the state represents a null or empty condition.

**Example:**
```rs
let diff = StateDiff {
    model_name: Some("Archon-v2".to_string()),
    is_loading: Some(true),
    session_started: true,
    is_generating: None,
    is_none: false,
};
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
