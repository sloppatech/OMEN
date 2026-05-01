## name

**Syntax:**
```rs
fn name(&self) -> &str
```

**Description:**  
Returns the identifier string of this planning tool for use within the agent's tools registry system.  

**Returns:**  
A static string slice containing `"advance_plan"`, uniquely identifying the tool.  

**Example:**  
```rs
let tool_name = advance_plan_tool.name(); // Returns "advance_plan"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [AdvancePlanTool](AdvancePlanTool.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
