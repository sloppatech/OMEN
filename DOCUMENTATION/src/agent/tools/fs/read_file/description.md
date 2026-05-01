## description

**Syntax:**
```rs
fn(&self) -> &str
```

**Description:**
Returns a descriptive string explaining that this tool reads file content from the filesystem, with optional support for line ranges. It explicitly advises using chunked reading (100-200 lines) for files exceeding 500 lines to prevent context window overflow.

**Parameters:**
None

**Example:**
```rs
// Usage within a tool call:
let desc = agent_tool.description();
println!("{}", desc);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [FileReadTool](FileReadTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
