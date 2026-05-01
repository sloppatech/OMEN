## name

**Syntax:**
```rs
fn name(&self) -> &str
```

**Description:**
Returns the unique identifier string for this specific tool configuration within the agent index.

**Returns:**
The constant string literal "scp_load".

**Example:**
```rs
let id = scp_tool.name(); // Returns "scp_load"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ScpLoadTool](ScpLoadTool.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
- [render_scp_summary](render_scp_summary.md)
- [render_scp_as_prompt](render_scp_as_prompt.md)
<!-- OMEN:SEE_ALSO:END -->
