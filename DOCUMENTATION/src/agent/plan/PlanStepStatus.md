## PlanStepStatus

**Syntax:**
```rs
pub enum PlanStepStatus {
    Pending,
    InProgress,
    Completed,
    Skipped,
    Failed,
}
```

**Description:**
Defines the lifecycle states for a step within an agent's execution plan.

**Example:**
```rs
// Usage in matching logic
if status == PlanStepStatus::Completed {
    // Handle completion
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PlanStep](PlanStep.md)
- [Plan](Plan.md)
- [new](new.md)
- [format_checklist](format_checklist.md)
- [format_for_system_prompt](format_for_system_prompt.md)
- [advance](advance.md)
<!-- OMEN:SEE_ALSO:END -->
