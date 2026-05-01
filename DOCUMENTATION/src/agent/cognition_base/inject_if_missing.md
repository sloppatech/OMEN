## inject_if_missing

**Syntax:**
```rs
pub fn inject_if_missing(system_msg: &mut Message, tools: &ToolRegistry)
```

**Description:**
Conditionally appends a generated tool usage section to the system message content if it is not already present and contains valid tool definitions.

**Parameters:**
- `system_msg` — A mutable reference to the `Message` struct whose content may be modified.
- `tools` — The `ToolRegistry` containing available tools used to generate the injection section.

**Example:**
```rs
// Ensures system message includes tool instructions if missing and valid
inject_if_missing(&mut my_message, &registry);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [build_section](build_section.md)
- [short_hash](short_hash.md)
- [summarize_adrs](summarize_adrs.md)
- [tool_signatures](tool_signatures.md)
<!-- OMEN:SEE_ALSO:END -->
