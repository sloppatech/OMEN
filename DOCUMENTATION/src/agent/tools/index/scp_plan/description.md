## description

**Syntax:**
```rs
fn description(&self) -> &str
```

**Description:**
Returns a textual representation describing the deterministic SCP planning process using GraphStore symbol matches and neighbor expansion.

**Returns:**
A string containing details about the file list representation and optional build behavior via `scp_build`.

**Example:**
```rs
let plan_info = tool.description();
println!("SCP Plan: {}", plan_info);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ScpPlanTool](ScpPlanTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
