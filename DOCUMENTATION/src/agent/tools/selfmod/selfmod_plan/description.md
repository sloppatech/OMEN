## description

**Syntax:**
```rs
fn description(&self) -> &str
```

**Description:**
Returns a summary string describing the intent to create a self-modification plan, including impact analysis and validation steps. This method provides metadata only and performs no repository modifications.

**Parameters:**
- `&self` — The instance of the planner requesting the description.

**Returns:**
A static string literal containing the descriptive text: "Create a self-modification plan (intent + proposed changes) with deterministic impact analysis and a validation plan. Does not modify the repo."

**Example:**
```rs
let plan = SelfModPlan::new();
println!("{}", plan.description());
// Output: Create a self-modification plan...
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SelfModPlanTool](SelfModPlanTool.md)
- [is_rust_source_path](is_rust_source_path.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
- [ChangeRecord](ChangeRecord.md)
<!-- OMEN:SEE_ALSO:END -->
