## CreatePlanTool

**Syntax:**
```rs
pub struct CreatePlanTool {
    pub plan: SharedPlan,
}
```

**Description:**
Represents a tool instance for creating plans, holding a shared reference to the `SharedPlan` state it manages.

**Parameters:**
- None (Struct definition only).

**Example:**
```rs
// Minimal usage example
let create_tool = CreatePlanTool { plan: my_shared_plan };
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
