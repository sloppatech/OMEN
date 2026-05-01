## name

**Syntax:**
```rs
pub fn name(&self) -> &str;
```

**Description:**
Returns the static string identifier for this plan type. It currently always returns `"selfmod_plan"`.

**Example:**
```rs
let plan = SelfModPlan::new();
assert_eq!(plan.name(), "selfmod_plan");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SelfModPlanTool](SelfModPlanTool.md)
- [is_rust_source_path](is_rust_source_path.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
- [ChangeRecord](ChangeRecord.md)
<!-- OMEN:SEE_ALSO:END -->
