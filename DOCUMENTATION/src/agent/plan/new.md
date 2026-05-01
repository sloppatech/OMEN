## new

**Syntax:**
```rs
pub fn new(title: String, step_descriptions: Vec<String>) -> Plan
```

**Description:**
Creates a new `Plan` instance with the specified title and steps. It initializes each step from the provided descriptions, setting the first step to `InProgress` and all subsequent steps to `Pending`.

**Parameters:**
- `title` — The title of the plan.
- `step_descriptions` — A vector of strings describing the individual steps in the plan.

**Returns:**
A new `Plan` object containing the provided title and a list of initialized `PlanStep` objects with assigned IDs and statuses.

**Example:**
```rs
let plan = Plan::new(
    "Deployment Guide".to_string(),
    vec![
        "Prepare environment".to_string(),
        "Run tests".to_string(),
        "Deploy to production".to_string()
    ]
);
// Result: First step has status InProgress, others are Pending.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PlanStepStatus](PlanStepStatus.md)
- [PlanStep](PlanStep.md)
- [Plan](Plan.md)
- [format_checklist](format_checklist.md)
- [format_for_system_prompt](format_for_system_prompt.md)
- [advance](advance.md)
<!-- OMEN:SEE_ALSO:END -->
