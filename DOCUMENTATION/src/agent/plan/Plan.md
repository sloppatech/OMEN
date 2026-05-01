## Plan

**Syntax:**
```rs
pub struct Plan {
    pub title: String,
    pub steps: Vec<PlanStep>,
}
```

**Description:**
Represents an executable plan containing a descriptive title and a vector of sequential execution steps.

**Example:**
```rs
let my_plan = Plan {
    title: String::from("Initialize System"),
    steps: Vec::new(),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PlanStep](PlanStep.md)
- [PlanStepStatus](PlanStepStatus.md)
- [new](new.md)
- [format_checklist](format_checklist.md)
- [format_for_system_prompt](format_for_system_prompt.md)
- [advance](advance.md)
<!-- OMEN:SEE_ALSO:END -->
