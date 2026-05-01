## push_to_log

**Syntax:**
```rs
pub fn push_to_log(&mut self, entry: ToolLogEntry)
```

**Description:**
Adds a new `ToolLogEntry` to the end of the tool call log and automatically removes the oldest entry if the total count exceeds 20. This maintains a fixed-size sliding window for recent logs.

**Parameters:**
- `entry` — The `ToolLogEntry` record to append to the log.

**Example:**
```rs
// Add an entry; if the log has more than 20 items, the first one is dropped.
tool_state.push_to_log(new_entry);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ToolState](ToolState.md)
- [default](default.md)
- [new](new.md)
- [begin_tool](begin_tool.md)
- [end_tool](end_tool.md)
<!-- OMEN:SEE_ALSO:END -->
