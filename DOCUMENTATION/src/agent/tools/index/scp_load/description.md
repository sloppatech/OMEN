## description

**Syntax:**
```rs
fn description(&self) -> &str;
```

**Description:**
Returns a string describing the tool's function: loading a previously-built Structured Context Package (SCP) by hash or explicit path and rendering it as summary, JSON, or prompt. This allows for context replay without recomputation.

**Parameters:**
None.

**Returns:**
A `&str` containing the description of the SCP loading operation.

**Example:**
```rs
let desc = scp_tool.description();
println!("{}", desc);
// Output: Load a previously-built Structured Context Package (SCP) by hash...
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ScpLoadTool](ScpLoadTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
- [render_scp_summary](render_scp_summary.md)
- [render_scp_as_prompt](render_scp_as_prompt.md)
<!-- OMEN:SEE_ALSO:END -->
