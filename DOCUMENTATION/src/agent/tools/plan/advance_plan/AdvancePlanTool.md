## AdvancePlanTool

**Syntax:**
```rs
pub struct AdvancePlanTool {
    pub plan: SharedPlan,
}
```

**Description:**
Structure representing an advance planning tool that holds a shared reference to a plan for coordinated agent operations.

**Parameters:**
None (struct definition)

**Example:**
```rs
let tool = AdvancePlanTool {
    plan: SharedPlan::new(),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
