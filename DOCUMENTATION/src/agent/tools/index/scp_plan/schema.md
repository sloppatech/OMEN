## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value;
```

**Description:**
Returns a JSON schema defining the parameters for the SCP planning tool.

**Returns:**
A `serde_json::Value` object containing property definitions for query, seed files, limits, representation type, build execution, and output directory configuration.

**Example:**
```rs
let config = plan_tool.schema();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ScpPlanTool](ScpPlanTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
