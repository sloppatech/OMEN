## format_for_system_prompt

**Syntax:**
```rs
pub fn format_for_system_prompt(&self) -> String
```

**Description:**
Constructs a formatted system message string representing the current state of the execution plan. It includes a checklist of steps and instructions specific to the active step or completion status.

**Returns:**
A `String` containing the markdown-formatted plan overview, including the active step ID (if any) and relevant procedural instructions.

**Example:**
```rs
// Assuming an in-progress plan with one completed step:
let prompt = agent.format_for_system_prompt();
println!("{}", prompt);
// Output might look like:
// ## Active Plan
// - [x] Initialize environment
// 
// You are currently executing step 2. When this step is complete, call advance_plan with step_id: 2 to mark it done and proceed to the next step. Do not skip steps without calling advance_plan.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PlanStepStatus](PlanStepStatus.md)
- [format_checklist](format_checklist.md)
- [PlanStep](PlanStep.md)
- [Plan](Plan.md)
- [new](new.md)
- [advance](advance.md)
<!-- OMEN:SEE_ALSO:END -->
