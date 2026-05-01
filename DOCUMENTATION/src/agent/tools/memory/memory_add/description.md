## description

**Syntax:**
```rs
fn description(&self) -> &str
```

**Description:**
Returns a string summarizing the tool's ability to add memory items (working, episodic, or factual) and optionally embed them into Qdrant for semantic retrieval.

**Returns:**
A reference to a `&str` containing the functional description of the memory addition process.

**Example:**
```rs
let desc = memory_add_tool.description();
println!("{}", desc);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MemoryAddTool](MemoryAddTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
