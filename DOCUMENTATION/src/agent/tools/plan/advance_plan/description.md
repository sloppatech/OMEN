## description

**Syntax:**
```rs
fn description(&self) -> &str
```

**Description:**
Returns a textual explanation of the plan advancement action used to mark steps as completed, skipped, or failed.

**Returns:**
A string slice describing the workflow update behavior and step advancement logic.

**Example:**
```rs
let tool_desc = plan_tool.description();
println!("Tool: {}", tool_desc);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [AdvancePlanTool](AdvancePlanTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
