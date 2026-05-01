## description

**Syntax:**
```rs
pub fn description(&self) -> &str
```

**Description:**
Returns a structured text describing how to create and present a multi-step task plan for user confirmation before execution begins. The method ensures that each step is defined as a single, concrete, actionable item.

**Parameters:**
- `&self` — The instance of the tool requesting this description.

**Returns:**
A string slice containing the instruction to call this method prior to complex tasks, detailing that the plan must be shown to the user for approval before proceeding.

**Example:**
```rs
// Usage within an agent loop
let tool = CreatePlan::new();
println!("{}", tool.description());
// Output: "Create a structured plan for a multi-step task..."
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CreatePlanTool](CreatePlanTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
