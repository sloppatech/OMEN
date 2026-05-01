## name

**Syntax:**
```rs
pub fn name(&self) -> &str;
```

**Description:**
Returns the unique identifier string for this tool, which is `"create_plan"`. This method allows the agent to identify the specific operation being performed.

**Parameters:**
- None

**Example:**
```rust
let tool = create_plan();
assert_eq!(tool.name(), "create_plan");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CreatePlanTool](CreatePlanTool.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
