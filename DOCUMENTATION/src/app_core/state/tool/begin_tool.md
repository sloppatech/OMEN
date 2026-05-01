## begin_tool

**Syntax:**
```rs
pub fn begin_tool(&mut self, name: String)
```

**Description:**
Initializes the executing tool state by setting its identifier and recording the current timestamp for tracking duration.

**Parameters:**
- `name` — The unique string identifier of the tool to begin execution.

**Example:**
```rs
state.begin_tool("edit".to_string());
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ToolState](ToolState.md)
- [default](default.md)
- [new](new.md)
- [push_to_log](push_to_log.md)
- [end_tool](end_tool.md)
<!-- OMEN:SEE_ALSO:END -->
