## default

**Syntax:**
```rs
fn default() -> Self
```

**Description:**
Creates a new instance of the `ToolState` struct with all fields initialized to their default values (empty or zero). This implementation satisfies the standard library's `Default` trait for this type.

**Example:**
```rs
let state = ToolState::default();
// state.pending_tool_call is None
// state.tool_confirm_index is 0
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [ToolState](ToolState.md)
- [push_to_log](push_to_log.md)
- [begin_tool](begin_tool.md)
- [end_tool](end_tool.md)
<!-- OMEN:SEE_ALSO:END -->
