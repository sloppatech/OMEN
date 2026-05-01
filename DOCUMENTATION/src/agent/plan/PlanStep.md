## PlanStep

**Syntax:**
```rs
pub struct PlanStep {
    pub id: usize,
    pub description: String,
    pub status: PlanStepStatus,
}
```

**Description:**
Represents a single step within an agent's execution plan, identified by a unique ID and current state.

**Example:**
```rs
let step = PlanStep { 
    id: 1, 
    description: "Initial Setup".to_string(), 
    status: PlanStepStatus::Pending 
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PlanStepStatus](PlanStepStatus.md)
- [Plan](Plan.md)
- [new](new.md)
- [format_checklist](format_checklist.md)
- [format_for_system_prompt](format_for_system_prompt.md)
- [advance](advance.md)
<!-- OMEN:SEE_ALSO:END -->
