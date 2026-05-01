## advance

**Syntax:**
```rs
pub fn advance(&mut self, step_id: usize, status: Option<PlanStepStatus>) -> Result<String, String>
```

**Description:**
Updates the status of a specific plan step and transitions the next pending step to InProgress. It validates that the target step is not already Completed, Skipped, or Failed before applying changes.

**Parameters:**
- `step_id` — The unique identifier of the plan step to update.
- `status` — Optional new status for the specified step; if omitted, defaults to `Completed`.

**Returns:**
A formatted string containing a confirmation message and the current checklist state (e.g., "Step 1 marked as Completed..."). Returns an error string if the step is not found or cannot be updated.

**Example:**
```rs
// Advance step 5 explicitly to Completed, triggering the next pending step
let result = plan.advance(5, Some(PlanStepStatus::Completed));
println!("Result: {}", result?);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PlanStepStatus](PlanStepStatus.md)
- [format_checklist](format_checklist.md)
- [PlanStep](PlanStep.md)
- [Plan](Plan.md)
- [new](new.md)
- [format_for_system_prompt](format_for_system_prompt.md)
<!-- OMEN:SEE_ALSO:END -->
